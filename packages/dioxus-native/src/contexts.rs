use blitz_shell::{BlitzShellEvent, BlitzShellProxy};
use dioxus_document::{Document, NoOpDocument};
use winit::window::WindowId;

use crate::DioxusNativeEvent;

/// Public context providing access to the event loop proxy.
/// This allows components to send custom events to the application.
#[derive(Clone)]
pub struct NativeContext {
    proxy: BlitzShellProxy,
    window_id: WindowId,
}

impl NativeContext {
    /// Create a new NativeContext.
    pub fn new(proxy: BlitzShellProxy, window_id: WindowId) -> Self {
        Self { proxy, window_id }
    }

    /// Get a clone of the shell proxy.
    pub fn proxy(&self) -> BlitzShellProxy {
        self.proxy.clone()
    }

    /// Get the current window id.
    pub fn window_id(&self) -> WindowId {
        self.window_id
    }

    /// Send an arbitrary embedder event.
    pub fn send_event<T: std::any::Any + Send + Sync + 'static>(&self, event: T) -> Result<(), ()> {
        self.proxy.send_event(BlitzShellEvent::embedder_event(event));
        Ok(())
    }
}

pub struct DioxusNativeDocument {
    pub(crate) proxy: BlitzShellProxy,
    pub(crate) window: WindowId,
}

impl DioxusNativeDocument {
    pub(crate) fn new(proxy: BlitzShellProxy, window: WindowId) -> Self {
        Self { proxy, window }
    }
}

impl Document for DioxusNativeDocument {
    fn eval(&self, _js: String) -> dioxus_document::Eval {
        NoOpDocument.eval(_js)
    }

    fn create_head_element(
        &self,
        name: &str,
        attributes: &[(&str, String)],
        contents: Option<String>,
    ) {
        let window = self.window;
        self.proxy.send_event(BlitzShellEvent::embedder_event(
            DioxusNativeEvent::CreateHeadElement {
                name: name.to_string(),
                attributes: attributes
                    .iter()
                    .map(|(name, value)| (name.to_string(), value.clone()))
                    .collect(),
                contents,
                window,
            },
        ));
    }

    fn set_title(&self, title: String) {
        self.create_head_element("title", &[], Some(title));
    }

    fn create_meta(&self, props: dioxus_document::MetaProps) {
        let attributes = props.attributes();
        self.create_head_element("meta", &attributes, None);
    }

    fn create_script(&self, props: dioxus_document::ScriptProps) {
        let attributes = props.attributes();
        self.create_head_element("script", &attributes, props.script_contents().ok());
    }

    fn create_style(&self, props: dioxus_document::StyleProps) {
        let attributes = props.attributes();
        self.create_head_element("style", &attributes, props.style_contents().ok());
    }

    fn create_link(&self, props: dioxus_document::LinkProps) {
        let attributes = props.attributes();
        self.create_head_element("link", &attributes, None);
    }

    fn create_head_component(&self) -> bool {
        true
    }
}
