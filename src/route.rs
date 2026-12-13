use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq, Debug)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/never-have-i-ever")]
    NeverHaveIEver,
    #[not_found]
    #[at("/404")]
    NotFound,
}

impl Route {
    /// Every route that needs its own `index.html` copy on the static host.
    /// Keep in sync with the "Add route entry points" step in CI.
    #[cfg(test)]
    pub const STATIC_PATHS: &'static [&'static str] = &["never-have-i-ever"];
}

#[cfg(test)]
mod tests {
    use super::Route;

    #[test]
    fn workflow_creates_an_entry_point_for_every_route() {
        let workflow = include_str!("../.github/workflows/build.yml");
        for path in Route::STATIC_PATHS {
            assert!(
                workflow.contains(path),
                "CI does not create /{path}/index.html"
            );
        }
    }
}
