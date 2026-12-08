use async_trait::async_trait;
use axum::{Extension, Router as AxumRouter};
use fluent_templates::{ArcLoader, FluentLoader};
use loco_rs::{
    app::{AppContext, Initializer},
    controller::views::{engines, ViewEngine},
    Error, Result,
};
use tracing::info;

const I18N_DIR: &str = "assets/i18n";
// Shared resources live outside the directory scanned for locale files.
const I18N_SHARED: &str = "assets/i18n-shared.ftl";
#[allow(clippy::module_name_repetitions)]
pub struct ViewEngineInitializer;

#[async_trait]
impl Initializer for ViewEngineInitializer {
    fn name(&self) -> String {
        "view-engine".to_string()
    }

    async fn after_routes(&self, router: AxumRouter, _ctx: &AppContext) -> Result<AxumRouter> {
        let tera_engine = build_view_engine()?;

        Ok(router.layer(Extension(ViewEngine::from(tera_engine))))
    }
}

fn build_view_engine() -> Result<engines::TeraView> {
    engines::TeraView::build_with_post_process(|tera| {
        if !std::path::Path::new(I18N_DIR).exists() {
            return Ok(());
        }
        let arc = ArcLoader::builder(&I18N_DIR, unic_langid::langid!("en-US"))
            .shared_resources(Some(&[I18N_SHARED.into()]))
            .customize(|bundle| bundle.set_use_isolating(false))
            .build()
            .map_err(|e| Error::string(&e.to_string()))?;
        tera.register_function("t", FluentLoader::new(arc));
        info!("locales loaded");
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use loco_rs::controller::views::ViewRenderer;

    #[test]
    fn renders_both_locales() {
        let engine = build_view_engine().unwrap();
        let html = engine
            .render("home/hello.html", serde_json::json!({}))
            .unwrap();
        assert!(html.contains("Hello World!"));
        assert!(html.contains("Hallo Welt!"));
    }
}
