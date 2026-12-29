use crate::engine::Context;
use crate::world::{Object, World};

/// Event emitted automatically whenever active scene switches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneChanged {
    pub from: String,
    pub to: String,
}

/// Trait for custom, strongly-typed game scenes (Inversion of Control).
///
/// Implement this trait on your own struct when you want full Rust type safety,
/// direct entity-to-entity interaction (e.g. with [`Pool<T>`](crate::pool::Pool) and
/// [`Handle<T>`](crate::pool::Handle)), and zero `Box<dyn Object>` / downcasting overhead.
/// Works for any genre: clickers, MOBAs, platformers, roguelikes, strategy, etc.
///
/// Use [`Scene::custom`] to add it to a [`SceneManager`], or [`Engine::run_app`](crate::engine::Engine::run_app)
/// for single-scene games.
///
/// # Example
/// ```rust,ignore
/// struct MobaMatch {
///     units: Pool<Unit>,
///     projectiles: Pool<Projectile>,
/// }
///
/// impl GameScene for MobaMatch {
///     fn fixed_update(&mut self, ctx: &mut Context, dt: f32) {
///         // Deterministic physics / combat step
///     }
///     fn update(&mut self, ctx: &mut Context) {
///         // Input, camera, spawning
///     }
///     fn draw_world(&self, ctx: &Context) {
///         // Draw units and projectiles
///     }
///     fn draw_ui(&self, ctx: &Context) {
///         // Draw HUD
///     }
/// }
/// ```
pub trait GameScene: 'static {
    /// Called once when this scene becomes active (including for the initial scene).
    fn on_enter(&mut self, _ctx: &mut Context) {}

    /// Called on a fixed timestep when [`Engine::with_fixed_timestep`](crate::engine::Engine::with_fixed_timestep) is configured.
    fn fixed_update(&mut self, _ctx: &mut Context, _dt: f32) {}

    /// Called once per frame for gameplay logic, input handling, and state updates.
    fn update(&mut self, _ctx: &mut Context) {}

    /// Called once per frame inside the active 2D world camera pass.
    fn draw_world(&self, _ctx: &Context) {}

    /// Called once per frame in screen space (UI layer) when virtual resolution is disabled.
    fn draw_ui(&self, _ctx: &Context) {}

    /// Called for non-text UI pass when virtual resolution is enabled. Defaults to [`draw_ui`](GameScene::draw_ui).
    fn draw_ui_non_text(&self, ctx: &Context) {
        self.draw_ui(ctx);
    }

    /// Called for native-resolution text UI pass when virtual resolution is enabled.
    fn draw_ui_text_only(&self, _ctx: &Context) {}

    /// Called just before switching away from this scene.
    fn on_exit(&mut self, _ctx: &mut Context) {}
}

enum SceneContent {
    World(World),
    Custom(Box<dyn GameScene>),
}

/// Discrete game scene containing either a declarative [`World`] or a custom [`GameScene`].
pub struct Scene {
    name: String,
    content: SceneContent,
    on_enter: Option<Box<dyn FnMut(&mut Context) + 'static>>,
    on_exit: Option<Box<dyn FnMut(&mut Context) + 'static>>,
}

impl Scene {
    /// Creates a new declarative [`Scene`] with the given name and [`World`].
    pub fn new(name: impl Into<String>, world: World) -> Self {
        Self {
            name: name.into(),
            content: SceneContent::World(world),
            on_enter: None,
            on_exit: None,
        }
    }

    /// Creates a new empty declarative [`Scene`] with an unpopulated [`World`].
    pub fn new_empty(name: impl Into<String>) -> Self {
        Self::new(name, World::new())
    }

    /// Creates a new [`Scene`] backed by a custom [`GameScene`] implementation.
    pub fn custom(name: impl Into<String>, handler: impl GameScene) -> Self {
        Self {
            name: name.into(),
            content: SceneContent::Custom(Box::new(handler)),
            on_enter: None,
            on_exit: None,
        }
    }

    /// Returns `true` if this scene is backed by a custom [`GameScene`].
    pub fn is_custom(&self) -> bool {
        matches!(self.content, SceneContent::Custom(_))
    }

    /// Attaches an `on_enter` callback triggered when this scene becomes active.
    pub fn on_enter<F: FnMut(&mut Context) + 'static>(mut self, callback: F) -> Self {
        self.on_enter = Some(Box::new(callback));
        self
    }

    /// Attaches an `on_exit` callback triggered just before this scene is deactivated
    /// and another scene takes over. Useful for stopping BGM, clearing UI state, etc.
    pub fn on_exit<F: FnMut(&mut Context) + 'static>(mut self, callback: F) -> Self {
        self.on_exit = Some(Box::new(callback));
        self
    }

    /// Internal: Triggers `on_enter` on both the custom handler (if any) and attached callback.
    pub fn trigger_on_enter(&mut self, ctx: &mut Context) {
        if let SceneContent::Custom(ref mut handler) = self.content {
            handler.on_enter(ctx);
        }
        if let Some(ref mut cb) = self.on_enter {
            (cb)(ctx);
        }
    }

    /// Internal: Triggers `on_exit` on both the custom handler (if any) and attached callback.
    pub fn trigger_on_exit(&mut self, ctx: &mut Context) {
        if let SceneContent::Custom(ref mut handler) = self.content {
            handler.on_exit(ctx);
        }
        if let Some(ref mut cb) = self.on_exit {
            (cb)(ctx);
        }
    }

    /// Runs fixed-timestep update (invoked for custom [`GameScene`] scenes).
    pub fn fixed_update(&mut self, ctx: &mut Context, dt: f32) {
        if let SceneContent::Custom(ref mut handler) = self.content {
            handler.fixed_update(ctx, dt);
        }
    }

    /// Updates the scene for the current frame.
    pub fn update(&mut self, ctx: &mut Context) {
        match &mut self.content {
            SceneContent::World(world) => world.update(ctx),
            SceneContent::Custom(handler) => {
                crate::trigger::TriggerSystem::run_all(ctx);
                handler.update(ctx);
            }
        }
    }

    /// Renders the scene's world-space layer inside the active camera pass.
    pub fn draw_world(&self, ctx: &Context) {
        match &self.content {
            SceneContent::World(world) => world.draw(),
            SceneContent::Custom(handler) => handler.draw_world(ctx),
        }
    }

    /// Renders the scene's screen-space UI layer.
    pub fn draw_ui(&self, ctx: &Context) {
        match &self.content {
            SceneContent::World(world) => world.draw_ui(),
            SceneContent::Custom(handler) => handler.draw_ui(ctx),
        }
    }

    /// Renders the non-text UI pass (used with virtual resolution).
    pub fn draw_ui_non_text(&self, ctx: &Context) {
        match &self.content {
            SceneContent::World(world) => world.draw_ui_non_text(),
            SceneContent::Custom(handler) => handler.draw_ui_non_text(ctx),
        }
    }

    /// Renders the text-only UI pass at native resolution (used with virtual resolution).
    pub fn draw_ui_text_only(&self, ctx: &Context) {
        match &self.content {
            SceneContent::World(world) => world.draw_ui_text_only(),
            SceneContent::Custom(handler) => handler.draw_ui_text_only(ctx),
        }
    }

    /// Returns `(world_count, ui_count, logic_count)` for debug overlay reporting.
    pub fn entity_counts(&self) -> (usize, usize, usize) {
        match &self.content {
            SceneContent::World(world) => (
                world.objects().len(),
                world.ui_objects().len(),
                world.logic_objects().len(),
            ),
            SceneContent::Custom(_) => (0, 0, 0),
        }
    }

    /// Adds a new entity to the scene's world-space layer.
    ///
    /// # Panics
    /// Panics if called on a custom [`GameScene`] created via [`Scene::custom`].
    pub fn add<O: Object + 'static>(&mut self, object: O) {
        self.world_mut().add(object);
    }

    /// Adds a new UI entity to the scene's screen-space UI layer.
    ///
    /// # Panics
    /// Panics if called on a custom [`GameScene`] created via [`Scene::custom`].
    pub fn add_ui<O: Object + 'static>(&mut self, object: O) {
        self.world_mut().add_ui(object);
    }

    /// Adds a scripted [`Sequence`](crate::sequence::Sequence) to the scene.
    ///
    /// # Panics
    /// Panics if called on a custom [`GameScene`] created via [`Scene::custom`].
    pub fn add_sequence(&mut self, sequence: crate::sequence::Sequence) {
        self.world_mut().add_sequence(sequence);
    }

    /// Returns the scene identifier name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns `Some(&World)` for declarative world scenes, or `None` for custom [`GameScene`]s.
    pub fn try_world(&self) -> Option<&World> {
        match &self.content {
            SceneContent::World(w) => Some(w),
            SceneContent::Custom(_) => None,
        }
    }

    /// Returns `Some(&mut World)` for declarative world scenes, or `None` for custom [`GameScene`]s.
    pub fn try_world_mut(&mut self) -> Option<&mut World> {
        match &mut self.content {
            SceneContent::World(w) => Some(w),
            SceneContent::Custom(_) => None,
        }
    }

    /// Returns a read-only reference to the scene's [`World`].
    ///
    /// # Panics
    /// Panics if this scene was created via [`Scene::custom`].
    pub fn world(&self) -> &World {
        self.try_world()
            .expect("Scene::world() called on a custom GameScene (use try_world() instead)")
    }

    /// Returns a mutable reference to the scene's [`World`].
    ///
    /// # Panics
    /// Panics if this scene was created via [`Scene::custom`].
    pub fn world_mut(&mut self) -> &mut World {
        self.try_world_mut()
            .expect("Scene::world_mut() called on a custom GameScene (use try_world_mut() instead)")
    }
}

/// Controller managing scene navigation and pending scene switches.
#[derive(Default)]
pub struct SceneManager {
    current_scene: usize,
    scenes: Vec<Scene>,
    pending_scene: Option<usize>,
    initial_entered: bool,
}

impl SceneManager {
    /// Creates a new empty [`SceneManager`].
    pub fn new_empty() -> Self {
        Self::default()
    }

    /// Creates a new [`SceneManager`] initialized with a list of scenes.
    pub fn new(scenes: Vec<Scene>) -> Self {
        Self {
            current_scene: 0,
            scenes,
            pending_scene: None,
            initial_entered: false,
        }
    }

    /// Registers a new [`Scene`] with the manager.
    pub fn add(&mut self, scene: Scene) {
        self.scenes.push(scene);
    }

    /// Schedules a scene switch by numeric index.
    pub fn load_scene(&mut self, id: usize) {
        if id < self.scenes.len() {
            self.pending_scene = Some(id);
        } else {
            eprintln!("[RustedEngine SceneManager] Invalid scene index {}", id);
        }
    }

    /// Schedules a scene switch by scene name. Returns `true` if the scene was found.
    pub fn switch_to(&mut self, name: &str) -> bool {
        if let Some(pos) = self.scenes.iter().position(|s| s.name() == name) {
            self.pending_scene = Some(pos);
            true
        } else {
            eprintln!("[RustedEngine SceneManager] Unknown scene '{}'", name);
            false
        }
    }

    /// Ensures the initial scene's `on_enter` lifecycle hook runs exactly once.
    pub fn ensure_initial_entered(&mut self, ctx: &mut Context) {
        if !self.initial_entered && !self.scenes.is_empty() {
            self.initial_entered = true;
            let name = self.scenes[self.current_scene].name().to_string();
            ctx.current_scene = name.clone();
            ctx.events.emit_signal("sys:scene_loaded");
            ctx.events.emit_signal(format!("sys:enter_scene_{}", name));
            self.scenes[self.current_scene].trigger_on_enter(ctx);
        }
    }

    /// Internal: Applies queued scene transitions at frame boundaries.
    pub fn update_pending(&mut self, ctx: &mut Context) {
        if let Some(next) = self
            .pending_scene
            .take()
            .filter(|&id| id < self.scenes.len())
        {
            let prev_name = self
                .scenes
                .get(self.current_scene)
                .map(|s| s.name().to_string())
                .unwrap_or_default();

            // Fire on_exit on the scene we are leaving.
            self.scenes[self.current_scene].trigger_on_exit(ctx);

            self.current_scene = next;
            self.initial_entered = true;
            let new_name = self.scenes[self.current_scene].name().to_string();
            ctx.current_scene = new_name.clone();

            // Emit automatic scene events and signals
            ctx.events.emit(SceneChanged {
                from: prev_name,
                to: new_name.clone(),
            });
            ctx.events.emit_signal("sys:scene_loaded");
            ctx.events.emit_signal(format!("sys:enter_scene_{}", new_name));

            // Run on_enter callback if present
            self.scenes[self.current_scene].trigger_on_enter(ctx);
        }
    }

    /// Returns the current active scene index.
    pub fn current_scene_index(&self) -> usize {
        self.current_scene
    }

    /// Returns a mutable reference to the active [`Scene`].
    pub fn get_current_scene(&mut self) -> &mut Scene {
        self.scenes
            .get_mut(self.current_scene)
            .expect("Invalid scene index")
    }

    /// Returns a slice of registered scenes.
    pub fn scenes(&self) -> &[Scene] {
        &self.scenes
    }
}

impl From<Scene> for SceneManager {
    fn from(scene: Scene) -> Self {
        Self::new(vec![scene])
    }
}

impl From<Vec<Scene>> for SceneManager {
    fn from(scenes: Vec<Scene>) -> Self {
        Self::new(scenes)
    }
}

/// Declarative `Scene` constructor macro building world-space, UI-space, and optional logic-space entity layers.
///
/// # Example
/// ```ignore
/// let s = scene! {
///     name: "Game",
///     objects: [player, enemy],
///     ui: [score_text],
/// };
/// ```
#[macro_export]
macro_rules! scene {
    (name: $name:expr, on_enter: $cb:expr, objects: [$($obj:expr),* $(,)?], ui: [$($ui:expr),* $(,)?], logic: [$($lg:expr),* $(,)?] $(,)?) => {{
        let w = $crate::world! {
            objects: [$($obj),*],
            ui: [$($ui),*],
            logic: [$($lg),*],
        };
        $crate::scene::Scene::new($name, w).on_enter($cb)
    }};
    (name: $name:expr, objects: [$($obj:expr),* $(,)?], ui: [$($ui:expr),* $(,)?], logic: [$($lg:expr),* $(,)?] $(,)?) => {{
        let w = $crate::world! {
            objects: [$($obj),*],
            ui: [$($ui),*],
            logic: [$($lg),*],
        };
        $crate::scene::Scene::new($name, w)
    }};
    (name: $name:expr, on_enter: $cb:expr, objects: [$($obj:expr),* $(,)?], ui: [$($ui:expr),* $(,)?] $(,)?) => {{
        let w = $crate::world! {
            objects: [$($obj),*],
            ui: [$($ui),*],
        };
        $crate::scene::Scene::new($name, w).on_enter($cb)
    }};
    (name: $name:expr, objects: [$($obj:expr),* $(,)?], ui: [$($ui:expr),* $(,)?] $(,)?) => {{
        let w = $crate::world! {
            objects: [$($obj),*],
            ui: [$($ui),*],
        };
        $crate::scene::Scene::new($name, w)
    }};
    (name: $name:expr, on_enter: $cb:expr, objects: [$($obj:expr),* $(,)?] $(,)?) => {{
        let w = $crate::world! {
            objects: [$($obj),*],
        };
        $crate::scene::Scene::new($name, w).on_enter($cb)
    }};
    (name: $name:expr, objects: [$($obj:expr),* $(,)?] $(,)?) => {{
        let w = $crate::world! {
            objects: [$($obj),*],
        };
        $crate::scene::Scene::new($name, w)
    }};
    (name: $name:expr, on_enter: $cb:expr, ui: [$($ui:expr),* $(,)?] $(,)?) => {{
        let w = $crate::world! {
            ui: [$($ui),*],
        };
        $crate::scene::Scene::new($name, w).on_enter($cb)
    }};
    (name: $name:expr, ui: [$($ui:expr),* $(,)?] $(,)?) => {{
        let w = $crate::world! {
            ui: [$($ui),*],
        };
        $crate::scene::Scene::new($name, w)
    }};
    (name: $name:expr $(,)?) => {{
        $crate::scene::Scene::new_empty($name)
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scene_on_enter_and_events() {
        let mut ctx = Context::new();
        let mut mgr = SceneManager::new(vec![
            Scene::new_empty("Menu"),
            Scene::new_empty("Game").on_enter(|ctx| {
                ctx.state.set_bool("game_entered", true);
            }),
        ]);

        mgr.switch_to("Game");
        mgr.update_pending(&mut ctx);

        assert_eq!(mgr.current_scene_index(), 1);
        assert!(ctx.state.get_bool("game_entered"));

        let events = ctx.events.poll::<SceneChanged>();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].from, "Menu");
        assert_eq!(events[0].to, "Game");

        assert!(ctx.events.poll_signal("sys:scene_loaded"));
        assert!(ctx.events.poll_signal("sys:enter_scene_Game"));
    }
}
