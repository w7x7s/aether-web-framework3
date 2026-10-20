//! # Radix Trie Node Representation

use aether_http::method::Method;

pub type HandlerId = u32;

#[derive(Clone, Debug)]
pub enum NodeType {
    Static,
    Param(String),
    CatchAll(String),
}

#[derive(Clone, Debug)]
pub struct RouteNode {
    pub prefix: String,
    pub node_type: NodeType,
    pub allowed_methods: u64,
    pub handlers: Vec<(Method, HandlerId)>,
    /// Per-method name for this node's dynamic segment. A level may be declared as
    /// `/users/{id}` for one method and `/users/{user}` for another; the radix level is
    /// shared (both compete for the same request segment), so the name each route used at
    /// registration is recorded here instead of collapsing to the first one registered.
    pub param_names: Vec<(Method, String)>,
    pub children: Vec<RouteNode>,
}

impl RouteNode {
    pub fn new(prefix: String, node_type: NodeType) -> Self {
        Self {
            prefix,
            node_type,
            allowed_methods: 0,
            handlers: Vec::new(),
            param_names: Vec::new(),
            children: Vec::new(),
        }
    }

    #[inline(always)]
    pub fn supports_method(&self, method: Method) -> bool {
        (self.allowed_methods & method.bitmask()) != 0
    }

    pub fn get_handler(&self, method: Method) -> Option<HandlerId> {
        if !self.supports_method(method) {
            return None;
        }
        self.handlers.iter().find(|(m, _)| *m == method).map(|(_, h)| *h)
    }

    pub fn add_handler(&mut self, method: Method, handler: HandlerId) {
        self.allowed_methods |= method.bitmask();
        self.handlers.push((method, handler));
    }

    /// Remember that `method` registered this dynamic segment under `name`. Re-registering
    /// the same method is already rejected as a duplicate route, so no entry is replaced.
    pub fn set_param_name(&mut self, method: Method, name: &str) {
        if !self.param_names.iter().any(|(m, n)| *m == method && n == name) {
            self.param_names.push((method, name.to_string()));
        }
    }

    /// The name `method` gave this segment, or `None` when it registered under the name
    /// already carried by [`NodeType`].
    pub fn param_name_for(&self, method: Method) -> Option<&str> {
        self.param_names
            .iter()
            .find(|(m, _)| *m == method)
            .map(|(_, n)| n.as_str())
    }
}

