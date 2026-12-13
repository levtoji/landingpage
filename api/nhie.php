<?php
/**
 * Room server for the online mode of "Never have I ever".
 *
 * Rooms are small JSON documents stored in ./data (one file per room, guarded
 * by an exit() prefix and a deny-all .htaccess). Clients poll `state` about
 * once a second; every change bumps the room version `v`.
 *
 * Requests: GET  ?action=state&code=ABCD[&v=12]
 *           POST {"action": ..., ...}  (sent as text/plain to avoid CORS preflights)
 *
 * Runs on PHP >= 7.4 without extensions.
 */

declare(strict_types=1);

const CODE_ALPHABET = 'ABCDEFGHJKLMNPQRSTUVWXYZ';
const CODE_LENGTH = 4;
const MAX_PLAYERS = 12;
const MAX_NAME_LEN = 20;
const MAX_DECK = 600;
const MAX_CUSTOM = 100;
const MAX_CUSTOM_LEN = 160;
const MAX_BODY = 65536;
const MAX_ROOMS = 500;
const ROOM_TTL = 86400;
/** Rooms one client (IP address) may create per CREATE_WINDOW seconds. */
const CREATE_LIMIT = 10;
const CREATE_WINDOW = 3600;
/** Upper bound for remembered clients, so the limiter file stays small. */
const MAX_LIMIT_ENTRIES = 5000;
const FILE_PREFIX = "<?php exit; ?>\n";
const ALLOWED_ORIGINS = [
    'https://perschin.net',
    'https://www.perschin.net',
    'http://localhost:8080',
    'http://localhost:8081',
    'http://127.0.0.1:8080',
    'http://127.0.0.1:8081',
];

function data_dir(): string
{
    $dir = getenv('NHIE_DATA_DIR') ?: __DIR__ . '/data';
    if (!is_dir($dir)) {
        mkdir($dir, 0700, true);
        file_put_contents(
            $dir . '/.htaccess',
            "<IfModule mod_authz_core.c>\n  Require all denied\n</IfModule>\n<IfModule !mod_authz_core.c>\n  Deny from all\n</IfModule>\n"
        );
        file_put_contents($dir . '/index.html', '');
    }
    return $dir;
}

function respond(int $status, array $body): void
{
    http_response_code($status);
    echo json_encode($body, JSON_UNESCAPED_UNICODE);
    exit;
}

function fail(int $status, string $error): void
{
    respond($status, ['error' => $error]);
}

function clean_text(string $text, int $max): string
{
    $text = trim((string) preg_replace('/\s+/u', ' ', $text));
    if (!preg_match_all('/./us', $text, $chars)) {
        return '';
    }
    return implode('', array_slice($chars[0], 0, $max));
}

function lower(string $text): string
{
    return function_exists('mb_strtolower') ? mb_strtolower($text, 'UTF-8') : strtolower($text);
}

function valid_code($code): string
{
    $code = strtoupper(is_string($code) ? $code : '');
    if (!preg_match('/^[' . CODE_ALPHABET . ']{' . CODE_LENGTH . '}$/', $code)) {
        fail(400, 'bad_code');
    }
    return $code;
}

function valid_mode($mode): string
{
    if (in_array($mode, ['points', 'fingers:3', 'fingers:5', 'fingers:10'], true)) {
        return $mode;
    }
    fail(400, 'bad_mode');
}

/** @return array{0: string[], 1: string[]} deck and custom questions */
function valid_deck($deck, $custom): array
{
    if (!is_array($custom) || count($custom) > MAX_CUSTOM) {
        fail(400, 'bad_custom');
    }
    $texts = [];
    foreach ($custom as $text) {
        $text = clean_text(is_string($text) ? $text : '', MAX_CUSTOM_LEN);
        if ($text === '') {
            fail(400, 'bad_custom');
        }
        $texts[] = $text;
    }
    if (!is_array($deck) || count($deck) > MAX_DECK) {
        fail(400, 'bad_deck');
    }
    $cards = [];
    foreach ($deck as $card) {
        if (!is_string($card) || !preg_match('/^([bc])(\d{1,4})$/', $card, $m)) {
            fail(400, 'bad_deck');
        }
        if ($m[1] === 'c' && (int) $m[2] >= count($texts)) {
            fail(400, 'bad_deck');
        }
        $cards[] = $card;
    }
    return [$cards, $texts];
}

function room_path(string $code): string
{
    return data_dir() . '/' . $code . '.php';
}

function read_room($handle): ?array
{
    rewind($handle);
    $raw = stream_get_contents($handle);
    if ($raw === false || strpos($raw, FILE_PREFIX) !== 0) {
        return null;
    }
    $room = json_decode(substr($raw, strlen(FILE_PREFIX)), true);
    return is_array($room) ? $room : null;
}

function write_room($handle, array &$room): void
{
    $room['v'] = ($room['v'] ?? 0) + 1;
    $room['updated'] = time();
    rewind($handle);
    ftruncate($handle, 0);
    fwrite($handle, FILE_PREFIX . json_encode($room, JSON_UNESCAPED_UNICODE));
    fflush($handle);
}

/** What clients may see: everything except token hashes. */
function public_room(string $code, array $room): array
{
    $players = array_map(static function (array $p): array {
        return ['id' => $p['id'], 'name' => $p['name'], 'score' => $p['score'], 'host' => $p['host']];
    }, $room['players']);
    return [
        'code' => $code,
        'v' => $room['v'],
        'mode' => $room['mode'],
        'deck' => $room['deck'],
        'custom' => $room['custom'],
        'pos' => $room['pos'],
        'players' => $players,
        'answers' => (object) $room['answers'],
    ];
}

function new_token(): string
{
    return bin2hex(random_bytes(16));
}

function add_player(array &$room, string $name, bool $host): array
{
    $name = clean_text($name, MAX_NAME_LEN);
    if ($name === '') {
        fail(400, 'bad_name');
    }
    foreach ($room['players'] as $p) {
        if (lower($p['name']) === lower($name)) {
            fail(409, 'name_taken');
        }
    }
    if (count($room['players']) >= MAX_PLAYERS) {
        fail(409, 'room_full');
    }
    $token = new_token();
    $id = $room['next_id']++;
    $room['players'][] = [
        'id' => $id,
        'name' => $name,
        'score' => 0,
        'host' => $host,
        'token' => hash('sha256', $token),
    ];
    return ['id' => $id, 'token' => $token];
}

/**
 * Per-client limit for creating rooms. Clients are stored only as salted
 * SHA-256 hashes of their IP address, together with the times of their
 * recent creates; entries older than CREATE_WINDOW are dropped.
 * Returns false when the client is over the limit.
 */
function allow_create(): bool
{
    $limit = (int) (getenv('NHIE_CREATE_LIMIT') ?: CREATE_LIMIT);
    $dir = data_dir();

    $salt_path = $dir . '/salt.php';
    $salt = is_file($salt_path) ? substr((string) file_get_contents($salt_path), strlen(FILE_PREFIX)) : '';
    if (strlen($salt) !== 64) {
        $salt = bin2hex(random_bytes(32));
        file_put_contents($salt_path, FILE_PREFIX . $salt, LOCK_EX);
    }
    $client = hash('sha256', $salt . ($_SERVER['REMOTE_ADDR'] ?? ''));

    $handle = fopen($dir . '/limits.php', 'c+');
    if ($handle === false) {
        return true;
    }
    flock($handle, LOCK_EX);
    $raw = stream_get_contents($handle);
    $hits = json_decode(substr((string) $raw, strlen(FILE_PREFIX)), true);
    if (!is_array($hits)) {
        $hits = [];
    }

    $now = time();
    foreach ($hits as $key => $times) {
        $times = array_values(array_filter(
            is_array($times) ? $times : [],
            static function ($t) use ($now): bool {
                return is_int($t) && $t > $now - CREATE_WINDOW;
            }
        ));
        if ($times === []) {
            unset($hits[$key]);
        } else {
            $hits[$key] = $times;
        }
    }

    $mine = $hits[$client] ?? [];
    $allowed = count($mine) < $limit;
    if ($allowed) {
        $mine[] = $now;
        $hits[$client] = $mine;
        if (count($hits) > MAX_LIMIT_ENTRIES) {
            $hits = array_slice($hits, -MAX_LIMIT_ENTRIES, null, true);
        }
    }

    ftruncate($handle, 0);
    rewind($handle);
    fwrite($handle, FILE_PREFIX . json_encode($hits));
    fflush($handle);
    flock($handle, LOCK_UN);
    fclose($handle);
    return $allowed;
}

function cleanup_rooms(): int
{
    $files = glob(data_dir() . '/[A-Z][A-Z][A-Z][A-Z].php') ?: [];
    $left = 0;
    foreach ($files as $file) {
        if (filemtime($file) < time() - ROOM_TTL) {
            @unlink($file);
        } else {
            $left++;
        }
    }
    return $left;
}

/**
 * Opens a room under an exclusive lock, lets $change modify it and saves it.
 * $change gets the room and the index of the requesting player.
 */
function with_room(string $code, string $token, bool $host_only, callable $change): void
{
    $path = room_path($code);
    $handle = @fopen($path, 'r+');
    if ($handle === false) {
        fail(404, 'no_room');
    }
    flock($handle, LOCK_EX);
    $room = read_room($handle);
    if ($room === null) {
        fail(404, 'no_room');
    }
    $hash = hash('sha256', $token);
    $me = null;
    foreach ($room['players'] as $i => $p) {
        if (hash_equals($p['token'], $hash)) {
            $me = $i;
        }
    }
    if ($me === null) {
        fail(403, 'not_in_room');
    }
    if ($host_only && !$room['players'][$me]['host']) {
        fail(403, 'not_host');
    }
    $change($room, $me);
    if (!$room['players']) {
        flock($handle, LOCK_UN);
        fclose($handle);
        @unlink($path);
        respond(200, ['closed' => true]);
    }
    write_room($handle, $room);
    flock($handle, LOCK_UN);
    fclose($handle);
    respond(200, ['room' => public_room($code, $room)]);
}

function new_deal(array &$room, array $input): void
{
    [$room['deck'], $room['custom']] = valid_deck($input['deck'] ?? null, $input['custom'] ?? []);
    $room['pos'] = 0;
    $room['answers'] = [];
}

// ---------------------------------------------------------------------------

header('Content-Type: application/json; charset=utf-8');
header('Cache-Control: no-store');
header('X-Content-Type-Options: nosniff');
$origin = $_SERVER['HTTP_ORIGIN'] ?? '';
if (in_array($origin, ALLOWED_ORIGINS, true)) {
    header('Access-Control-Allow-Origin: ' . $origin);
    header('Vary: Origin');
}

$method = $_SERVER['REQUEST_METHOD'] ?? 'GET';
if ($method === 'GET') {
    if (($_GET['action'] ?? '') !== 'state') {
        fail(400, 'bad_action');
    }
    $code = valid_code($_GET['code'] ?? '');
    $handle = @fopen(room_path($code), 'r');
    if ($handle === false) {
        fail(404, 'no_room');
    }
    flock($handle, LOCK_SH);
    $room = read_room($handle);
    flock($handle, LOCK_UN);
    fclose($handle);
    if ($room === null) {
        fail(404, 'no_room');
    }
    if (isset($_GET['v']) && (int) $_GET['v'] === $room['v']) {
        respond(200, ['unchanged' => true]);
    }
    respond(200, ['room' => public_room($code, $room)]);
}
if ($method !== 'POST') {
    fail(405, 'bad_method');
}

$raw = file_get_contents('php://input', false, null, 0, MAX_BODY + 1);
if ($raw === false || strlen($raw) > MAX_BODY) {
    fail(413, 'too_large');
}
$input = json_decode($raw, true);
if (!is_array($input)) {
    fail(400, 'bad_json');
}
$action = $input['action'] ?? '';
$token = is_string($input['token'] ?? null) ? $input['token'] : '';

switch ($action) {
    case 'create':
        if (!allow_create()) {
            header('Retry-After: ' . CREATE_WINDOW);
            fail(429, 'rate_limited');
        }
        if (cleanup_rooms() >= MAX_ROOMS) {
            fail(503, 'too_many_rooms');
        }
        $room = [
            'v' => 0,
            'mode' => valid_mode($input['mode'] ?? 'points'),
            'deck' => [],
            'custom' => [],
            'pos' => 0,
            'players' => [],
            'answers' => [],
            'next_id' => 0,
        ];
        new_deal($room, $input);
        $me = add_player($room, is_string($input['name'] ?? null) ? $input['name'] : '', true);
        for ($try = 0; $try < 20; $try++) {
            $code = '';
            for ($i = 0; $i < CODE_LENGTH; $i++) {
                $code .= CODE_ALPHABET[random_int(0, strlen(CODE_ALPHABET) - 1)];
            }
            $handle = @fopen(room_path($code), 'x');
            if ($handle !== false) {
                flock($handle, LOCK_EX);
                write_room($handle, $room);
                flock($handle, LOCK_UN);
                fclose($handle);
                respond(200, $me + ['room' => public_room($code, $room)]);
            }
        }
        fail(503, 'no_free_code');
        break;

    case 'join':
        $code = valid_code($input['code'] ?? '');
        $handle = @fopen(room_path($code), 'r+');
        if ($handle === false) {
            fail(404, 'no_room');
        }
        flock($handle, LOCK_EX);
        $room = read_room($handle);
        if ($room === null) {
            fail(404, 'no_room');
        }
        $me = add_player($room, is_string($input['name'] ?? null) ? $input['name'] : '', false);
        write_room($handle, $room);
        flock($handle, LOCK_UN);
        fclose($handle);
        respond(200, $me + ['room' => public_room($code, $room)]);
        break;

    case 'next':
    case 'prev':
        with_room(valid_code($input['code'] ?? ''), $token, false, static function (array &$room) use ($input, $action): void {
            // Only move if nobody else moved first, so two quick taps skip one card, not two.
            if (($input['from'] ?? null) !== $room['pos']) {
                return;
            }
            $room['pos'] = $action === 'next'
                ? min($room['pos'] + 1, count($room['deck']))
                : max($room['pos'] - 1, 0);
        });
        break;

    case 'answer':
        with_room(valid_code($input['code'] ?? ''), $token, false, static function (array &$room, int $me) use ($input): void {
            $pos = $room['pos'];
            if (($input['pos'] ?? null) !== $pos || $pos >= count($room['deck'])) {
                return;
            }
            $player = &$room['players'][$me];
            $key = (string) $pos;
            $answered = $room['answers'][$key] ?? [];
            if (in_array($player['id'], $answered, true)) {
                $room['answers'][$key] = array_values(array_diff($answered, [$player['id']]));
                $player['score'] = max(0, $player['score'] - 1);
                return;
            }
            if (strpos($room['mode'], 'fingers:') === 0) {
                $lives = (int) substr($room['mode'], 8);
                if ($player['score'] >= $lives) {
                    return;
                }
                $alive = 0;
                foreach ($room['players'] as $p) {
                    $alive += $p['score'] < $lives ? 1 : 0;
                }
                if (count($room['players']) >= 2 && $alive <= 1) {
                    return; // game already won
                }
            }
            $answered[] = $player['id'];
            $room['answers'][$key] = $answered;
            $player['score']++;
        });
        break;

    case 'deal':
        with_room(valid_code($input['code'] ?? ''), $token, true, static function (array &$room) use ($input): void {
            new_deal($room, $input);
            if (!empty($input['reset_scores'])) {
                foreach ($room['players'] as &$p) {
                    $p['score'] = 0;
                }
            }
        });
        break;

    case 'mode':
        with_room(valid_code($input['code'] ?? ''), $token, true, static function (array &$room) use ($input): void {
            $room['mode'] = valid_mode($input['mode'] ?? null);
        });
        break;

    case 'remove':
    case 'leave':
        with_room(valid_code($input['code'] ?? ''), $token, $action === 'remove', static function (array &$room, int $me) use ($input, $action): void {
            $id = $action === 'leave' ? $room['players'][$me]['id'] : ($input['id'] ?? null);
            $was_host = false;
            foreach ($room['players'] as $i => $p) {
                if ($p['id'] === $id) {
                    $was_host = $p['host'];
                    array_splice($room['players'], $i, 1);
                    break;
                }
            }
            foreach ($room['answers'] as $key => $ids) {
                $room['answers'][$key] = array_values(array_diff($ids, [$id]));
            }
            if ($was_host && $room['players']) {
                $room['players'][0]['host'] = true;
            }
        });
        break;

    default:
        fail(400, 'bad_action');
}
