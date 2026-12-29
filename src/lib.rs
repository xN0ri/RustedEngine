//! # 🦀 RustyEngine
//!
//! A lightweight, modular 2D game engine framework in Rust built on top of [Macroquad](https://macroquad.rs/).
//! Designed to eliminate repetitive boilerplate while maintaining performance, safety, and flexible control.
//!
//! ## Core Architecture
//!
//! - **World & UI Layering**: Separate rendering targets for 2D world camera entities vs screen-space UI elements.
//! - **Generic Entity Behaviors**: Wrap any entity (`Sprite`, `Text`, `ParticleEmitter`, `ProgressBar`, `Panel`) in [`Behavior`](object::Behavior) to attach custom data and per-frame update closures.
//! - **Declarative World Initialization**: Use [`world!`] and [`world_objects!`] macros to instantiate entity layers concisely.
//! - **State Store & Save Files**: Built-in [`StateStore`](state::StateStore) with JSON serialization support via Serde.
//! - **Action Mapping**: Bind hardware inputs (keys and mouse buttons) to high-level named actions with [`ActionMap`](actions::ActionMap).
//! - **Post-Processing Shaders**: Custom material GLSL post-processing pipeline ([`PostProcess`](postprocess::PostProcess)) with nearest-neighbor pixel art filtering.
//! - **Generic Resources**: Type-keyed global resource store ([`Resources`](resources::Resources)) available on every [`Context`](engine::Context) via `ctx.resources`.
//! - **Content Pipeline**: Generic JSON data loading ([`load_content`](content::load_content), [`load_content_dir`](content::load_content_dir)) for any `Deserialize` type.
//! - **Trigger System**: Condition→action rule engine operating on [`Resources`](resources::Resources) ([`TriggerSystem`](trigger::TriggerSystem)).
//! - **Panel System**: Generic layered, interactive UI panel manager ([`PanelManager`](panel_manager::PanelManager)).

pub mod actions;
pub mod animated_texture;
pub mod asset_manager;
pub mod audio;
pub mod bitmap_font;
pub mod camera;
pub mod colors;
pub mod content;
pub mod draggable;
pub mod engine;
pub mod events;
pub mod geometry;
pub mod input;
pub mod math;
pub mod object;
pub mod panel_manager;
pub mod particles;
pub mod pool;
pub mod postprocess;
pub mod prelude;
pub mod resources;
pub mod rng;
pub mod save_system;
pub mod scene;
pub mod sequence;
pub mod state;
pub mod tilemap;
pub mod time;
pub mod trigger;
pub mod tween;
pub mod ui;
pub mod window;
pub mod world;

pub use animated_texture::AnimatedSprite;
pub use bitmap_font::{BitmapFont, GlyphInfo, register_font_id};
pub use content::{ContentError, load_content, load_content_dir};
pub use events::EventBus;
pub use geometry::{Capsule, Circle, Segment};
pub use math::{Vec2Ext, smooth_damp, smooth_damp_vec2};
pub use panel_manager::{DesktopWindow, PanelId, PanelManager, WindowPanel};
pub use pool::{Handle, Pool};
pub use resources::Resources;
pub use rng::{
    Noise, Rng, ShuffleBag, WeightedList, random_angle, random_bool, random_choose,
    random_choose_mut, random_color, random_in_annulus, random_in_circle, random_in_rect,
    random_in_sector, random_in_triangle, random_normal, random_on_circle,
    random_on_rect_perimeter, random_on_segment, random_range, random_range_i32,
    random_range_usize, random_sample, random_shuffle, random_sign, random_spread,
};
pub use save_system::{SaveError, SaveSlotMeta, SaveSystem};
pub use scene::{GameScene, SceneChanged, SceneManager};
pub use sequence::{SequenceBuilder, Step};
pub use tilemap::{TileCollision, Tilemap};
pub use trigger::{Trigger, TriggerSystem};
pub use tween::{Easing, Tween, TweenVec2};
pub use ui::{
    Align, Button, Checkbox, Column, Container, CrossAxisAlignment, Div, DivDirection, Gap, Grid, HBox, Image,
    LayoutAlign, LayoutJustify, MainAxisAlignment, Margin, Padding, Panel as UiPanel, ProgressBar,
    RevealMode, RichText, RichTextObject, Row, ScrollMode, Slider, Text, TextAlign, TextAlignment, TextField,
    TextLog, TextLogLine, TextSpan, Tooltip, UIAnchor, VBox, UI, margin, padding, parse_color, parse_rich_text, rich_text,
};

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use macroquad::color::{RED, WHITE};
    use macroquad::input::KeyCode;
    use macroquad::math::vec2;

    #[test]
    fn test_state_store_and_serde() {
        let mut store = StateStore::new();
        store.set_bool("door_open", true);
        store.set_int("gold", 100);
        store.increment("gold", 50);
        store.set_text("player_name", "Hero");

        assert!(store.get_bool("door_open"));
        assert_eq!(store.get_int("gold"), 150);
        assert_eq!(store.get_text("player_name"), "Hero");

        // Save & Load JSON
        let temp_path = std::env::temp_dir().join("rusty_engine_test_state.json");
        let path_str = temp_path.to_str().unwrap();

        store.save_to_file(path_str).unwrap();
        let loaded = StateStore::load_from_file(path_str).unwrap();

        assert!(loaded.get_bool("door_open"));
        assert_eq!(loaded.get_int("gold"), 150);
        assert_eq!(loaded.get_text("player_name"), "Hero");

        let _ = std::fs::remove_file(temp_path);
    }

    #[test]
    fn test_action_map() {
        let mut actions = ActionMap::new();
        actions.bind_key("jump", KeyCode::Space);
        actions.bind_mouse("attack", Side::Left);

        actions.unbind("jump");
        assert!(!actions.is_down("jump"));
    }

    #[test]
    fn test_text_typewriter() {
        let mut text = Text::new("Hello", vec2(0.0, 0.0), 20.0, WHITE).with_typewriter(10.0);

        assert!(!text.is_finished());
        text.skip();
        assert_eq!(text.content, "Hello");
        assert!(text.is_finished());
    }

    #[test]
    fn test_ui_bring_to_front_and_count() {
        let p1 = UiPanel::new(vec2(0.0, 0.0), vec2(100.0, 100.0)).with_tag("panel1");
        let p2 = UiPanel::new(vec2(10.0, 10.0), vec2(100.0, 100.0)).with_tag("panel2");

        let ui = UI::new(vec![Box::new(p1), Box::new(p2)]);
        let world = World::new_with_ui(vec![], vec![Box::new(ui)]);

        assert_eq!(world.count_ui_by_tag("UI"), 1);
    }

    #[test]
    fn test_object_set_text() {
        let mut text = Text::new("Old text", vec2(0.0, 0.0), 20.0, WHITE);
        text.set_text("New text");
        assert_eq!(text.content, "New text");
    }

    #[test]
    fn test_world_macros() {
        let t1 = Text::new("T1", vec2(0.0, 0.0), 10.0, WHITE);
        let t2 = Text::new("T2", vec2(0.0, 0.0), 10.0, WHITE);
        let p1 = UiPanel::new(vec2(0.0, 0.0), vec2(50.0, 50.0));

        let w_full = world! {
            objects: [t1, t2],
            ui: [p1],
        };

        assert_eq!(w_full.objects().len(), 2);
        assert_eq!(w_full.ui_objects().len(), 1);

        let t3 = Text::new("T3", vec2(0.0, 0.0), 10.0, WHITE);
        let w_no_ui = world! {
            objects: [t3],
        };

        assert_eq!(w_no_ui.objects().len(), 1);
        assert_eq!(w_no_ui.ui_objects().len(), 0);
    }

    #[test]
    fn test_hidden_and_deactivated() {
        let rect = Rectangle::new(vec2(0.0, 0.0), vec2(10.0, 10.0), 0.0, WHITE)
            .hidden()
            .deactivated();
        assert!(!rect.is_visible());
        assert!(!rect.is_active());

        let button = Button::new("Click")
            .with_size(vec2(10.0, 10.0))
            .hidden()
            .deactivated();
        assert!(!button.is_visible());
        assert!(!button.is_active());

        let text = Text::new("Hi", vec2(0.0, 0.0), 12.0, WHITE)
            .hidden()
            .deactivated();
        assert!(!text.is_visible());
        assert!(!text.is_active());

        let panel = UiPanel::new(vec2(0.0, 0.0), vec2(100.0, 100.0))
            .hidden()
            .deactivated();
        assert!(!panel.is_visible());
        assert!(!panel.is_active());

        let progress = ProgressBar::new(vec2(0.0, 0.0), vec2(100.0, 10.0), 0.5)
            .hidden()
            .deactivated();
        assert!(!progress.is_visible());
        assert!(!progress.is_active());

        let behavior_obj = Behavior::new(
            Rectangle::new(vec2(0.0, 0.0), vec2(10.0, 10.0), 0.0, WHITE),
            (),
        )
        .hidden()
        .deactivated();
        assert!(!behavior_obj.is_visible());
        assert!(!behavior_obj.is_active());

        let ui = UI::new(vec![]).hidden().deactivated();
        assert!(!ui.is_visible());
        assert!(!ui.is_active());
    }

    #[test]
    fn test_text_field() {
        let mut tf = TextField::new(vec2(10.0, 10.0), vec2(200.0, 30.0), "Enter name...")
            .with_text("Player1")
            .with_max_length(10)
            .without_decoration()
            .hidden()
            .deactivated();

        assert_eq!(tf.text, "Player1");
        assert_eq!(tf.placeholder, "Enter name...");
        assert!(!tf.decorated);
        assert!(!tf.is_visible());
        assert!(!tf.is_active());

        tf.set_focused(true);
        assert!(tf.is_focused());
    }

    #[test]
    fn test_text_word_wrap() {
        let text = Text::new(
            "Hello world this is a long line",
            vec2(0.0, 0.0),
            16.0,
            WHITE,
        )
        .with_max_width(100.0);

        // Dummy measure: 10 pixels per char
        let measure = |s: &str| s.len() as f32 * 10.0;

        // "Hello world" (110 > 100) -> "Hello" (50)
        // "world this" (100 <= 100) -> "world this" (100)
        // "is a long" (90 <= 100) -> "is a long" (90)
        // "line" (40 <= 100) -> "line" (40)
        let wrapped = text.wrap_lines_with(&text.content, 100.0, measure);
        assert_eq!(wrapped.len(), 4);
        assert_eq!(wrapped[0], "Hello");
        assert_eq!(wrapped[1], "world this");
        assert_eq!(wrapped[2], "is a long");
        assert_eq!(wrapped[3], "line");

        // Test with explicit newlines
        let multiline_text = Text::new("Line 1\nLine 2 is long", vec2(0.0, 0.0), 16.0, WHITE);
        let wrapped2 = multiline_text.wrap_lines_with(&multiline_text.content, 100.0, measure);
        assert_eq!(wrapped2[0], "Line 1");
        assert_eq!(wrapped2[1], "Line 2 is");
        assert_eq!(wrapped2[2], "long");
    }

    #[test]
    fn test_animated_sprite() {
        let anim = AnimatedSprite::new(vec2(10.0, 10.0), vec2(32.0, 32.0), vec![], 10.0)
            .with_tag("anim_rec")
            .with_looping(false)
            .hidden()
            .deactivated();

        assert_eq!(anim.tag, "anim_rec");
        assert!(!anim.looping);
        assert!(!anim.is_visible());
        assert!(!anim.is_active());
        assert_eq!(anim.current_frame(), 0);
        assert_eq!(
            anim.bounds(),
            Some(macroquad::math::Rect::new(10.0, 10.0, 32.0, 32.0))
        );
    }

    #[test]
    fn test_panel_scroll_options() {
        let panel = UiPanel::new(vec2(0.0, 0.0), vec2(100.0, 100.0))
            .with_clip_content(true)
            .with_smooth_scroll(false)
            .with_content_height(500.0);

        assert!(panel.clip_content);
        assert!(!panel.smooth_scroll);
        assert_eq!(panel.content_height, Some(500.0));
    }

    struct DummyPanel;
    impl Panel for DummyPanel {
        fn update(&mut self, _dt: f32) {}
        fn draw(&self, _rect: macroquad::math::Rect) {}
    }

    #[test]
    fn test_panel_manager_as_object() {
        let mut panel_mgr = PanelManager::new();
        panel_mgr.add(
            DummyPanel,
            macroquad::math::Rect::new(0.0, 0.0, 100.0, 100.0),
        );
        let mut world = world! {
            objects: [],
            ui: [panel_mgr],
        };

        assert_eq!(world.ui_objects().len(), 1);
        let found = world.find_ui_typed_mut::<PanelManager>();
        assert!(found.is_some());
        assert_eq!(found.unwrap().len(), 1);
    }

    #[test]
    fn test_ergonomic_scene_and_world_api() {
        let mut scene = Scene::new_empty("GameScene");

        struct DummyObj;
        impl Object for DummyObj {
            fn draw(&self) {}
        }

        let obj_a = DummyObj;
        let obj_b = DummyObj;
        let obj_c = DummyObj;

        scene.add(obj_a);
        scene.add_ui(obj_b);
        scene.add_ui(obj_c);

        assert_eq!(scene.name(), "GameScene");
        assert_eq!(scene.world_mut().objects().len(), 1);
        assert_eq!(scene.world_mut().ui_objects().len(), 2);
    }

    #[test]
    fn test_logic_object() {
        struct Counter {
            val: i32,
        }
        let logic = LogicObject::logic(Counter { val: 10 }).update(|obj, _ctx| {
            obj.data.val += 1;
        });

        let mut world = World::new();
        world.add(logic);
        assert_eq!(world.objects().len(), 1);
    }

    #[test]
    fn test_scene_add_sequence() {
        let mut scene = Scene::new_empty("Boot");

        let seq = Sequence::new(vec![
            Step::SetFlag {
                key: "seq_done".into(),
                value: StateValue::Bool(true),
            },
            Step::End,
        ]);
        scene.add_sequence(seq);

        let mut ctx = Context::new();
        scene.world_mut().update(&mut ctx);

        assert!(ctx.state.get_bool("seq_done"));
    }

    #[test]
    fn test_logic_layer_isolation() {
        let mut world = World::new();

        let logic_obj = LogicObject::logic(()).update(|_obj, ctx| {
            ctx.state.set_bool("logic_updated", true);
        });

        world.add_logic(logic_obj);

        assert_eq!(world.objects().len(), 0);
        assert_eq!(world.ui_objects().len(), 0);
        assert_eq!(world.logic_objects().len(), 1);

        let mut ctx = Context::new();
        world.update(&mut ctx);

        assert!(ctx.state.get_bool("logic_updated"));
    }

    #[test]
    fn test_text_log_max_lines() {
        use macroquad::color::WHITE;
        use macroquad::math::vec2;

        let mut log = crate::ui::TextLog::new(vec2(0.0, 0.0), vec2(200.0, 100.0), 16.0, WHITE)
            .with_max_lines(3);

        log.push_line("Line 1");
        log.push_line("Line 2");
        log.push_line("Line 3");
        assert_eq!(log.lines(), vec!["Line 1", "Line 2", "Line 3"]);

        // Push 4th line -> should evict Line 1
        log.push_line("Line 4");
        assert_eq!(log.lines(), vec!["Line 2", "Line 3", "Line 4"]);

        // Push multi-line string with newlines
        log.push_line("Line 5\nLine 6");
        assert_eq!(log.lines(), vec!["Line 4", "Line 5", "Line 6"]);

        // set_text replaces last line
        log.set_text("Line 6 (updated)");
        assert_eq!(log.lines(), vec!["Line 4", "Line 5", "Line 6 (updated)"]);

        // with_max_lines trims existing buffer if lowered
        let trimmed_log = log.with_max_lines(2);
        assert_eq!(trimmed_log.lines(), &["Line 5", "Line 6 (updated)"]);
    }

    #[test]
    fn test_ui_screen_alignment() {
        use crate::ui::{Padding, Panel, TextLog, UIAnchor};
        use macroquad::color::WHITE;
        use macroquad::math::vec2;

        let log = TextLog::new(vec2(0.0, 0.0), vec2(100.0, 100.0), 16.0, WHITE)
            .fit_to_screen_padding(20.0);

        assert!(log.auto_screen_size);
        assert_eq!(log.screen_padding, 20.0);

        let panel = Panel::new(vec2(0.0, 0.0), vec2(200.0, 200.0))
            .fullscreen();

        assert!(panel.auto_screen_size);

        // Vec2 still works (From<Vec2> impl)
        let anchor_pos = UIAnchor::TopRight.compute_position(vec2(100.0, 50.0), vec2(10.0, 10.0));
        assert!(anchor_pos.x >= 0.0);
        assert_eq!(anchor_pos.y, 10.0);

        // Padding::only — different sides
        let p = Padding::only(5.0, 10.0, 15.0, 20.0);
        assert_eq!(p.left, 5.0);
        assert_eq!(p.top, 10.0);
        assert_eq!(p.right, 15.0);
        assert_eq!(p.bottom, 20.0);

        // Padding::all — uniform
        let p_all = Padding::all(8.0);
        assert_eq!(p_all.left, 8.0);
        assert_eq!(p_all.right, 8.0);

        // Padding::symmetric
        let p_sym = Padding::symmetric(4.0, 12.0);
        assert_eq!(p_sym.left, 4.0);
        assert_eq!(p_sym.right, 4.0);
        assert_eq!(p_sym.top, 12.0);
        assert_eq!(p_sym.bottom, 12.0);

        // f32 -> Padding
        let p_f32: Padding = 6.0_f32.into();
        assert_eq!(p_f32.left, 6.0);

        // (f32, f32) tuple -> Padding
        let p_tuple: Padding = (3.0_f32, 7.0_f32).into();
        assert_eq!(p_tuple.left, 3.0);
        assert_eq!(p_tuple.top, 7.0);

        // (f32, f32, f32, f32) tuple -> Padding
        let p_tuple4: Padding = (1.0_f32, 2.0_f32, 3.0_f32, 4.0_f32).into();
        assert_eq!(p_tuple4.left, 1.0);
        assert_eq!(p_tuple4.bottom, 4.0);

        // UIAnchor::BottomRight with Padding::only
        let br = UIAnchor::BottomRight.compute_position(
            vec2(100.0, 50.0),
            Padding::only(0.0, 0.0, 20.0, 10.0),
        );
        // screen 800x600 (safe_screen), so: x = 800 - 100 - 20 = 680, y = 600 - 50 - 10 = 540
        assert_eq!(br.x, 680.0);
        assert_eq!(br.y, 540.0);
    }

    #[test]
    fn test_rich_text_bbcode_parsing() {
        use macroquad::color::{Color, WHITE, RED};

        // Test parse_color
        assert_eq!(parse_color("gold"), Some(Color::from_rgba(255, 215, 0, 255)));
        assert_eq!(parse_color("#FF0000"), Some(Color::from_rgba(255, 0, 0, 255)));
        assert_eq!(parse_color("invalid_color"), None);

        // Test parse_rich_text with [color=gold]
        let input = "Zdobyłeś [color=gold]100 złota[/color] i [color=#00FF00]Miecz[/color]!";
        let spans = parse_rich_text(input, WHITE);

        assert_eq!(spans.len(), 5);
        assert_eq!(spans[0].text, "Zdobyłeś ");
        assert_eq!(spans[0].color, WHITE);

        assert_eq!(spans[1].text, "100 złota");
        assert_eq!(spans[1].color, Color::from_rgba(255, 215, 0, 255));

        assert_eq!(spans[2].text, " i ");
        assert_eq!(spans[2].color, WHITE);

        assert_eq!(spans[3].text, "Miecz");
        assert_eq!(spans[3].color, Color::from_rgba(0, 255, 0, 255));

        assert_eq!(spans[4].text, "!");
        assert_eq!(spans[4].color, WHITE);

        // Test nested or fallback colors
        let input_nested = "[color=red]Red [color=blue]Blue[/color] Red[/color] White";
        let spans_nested = parse_rich_text(input_nested, WHITE);
        assert_eq!(spans_nested.len(), 4);
        assert_eq!(spans_nested[0].text, "Red ");
        assert_eq!(spans_nested[0].color, RED);
        assert_eq!(spans_nested[1].text, "Blue");
        assert_eq!(spans_nested[1].color, Color::from_rgba(0, 122, 255, 255));
        assert_eq!(spans_nested[2].text, " Red");
        assert_eq!(spans_nested[2].color, RED);
        assert_eq!(spans_nested[3].text, " White");
        assert_eq!(spans_nested[3].color, WHITE);
    }

    #[test]
    fn test_deferred_spawn_and_destruction() {
        let mut world = World::new();
        let mut ctx = Context::new();

        // Spawn a sprite and a logic object via Context
        ctx.spawn(Sprite::solid(vec2(10.0, 10.0), vec2(32.0, 32.0), RED).with_tag("player"));
        let mut logic_obj = LogicObject::logic(100).with_tag("spawner");
        logic_obj.destroy(); // Mark logic object for immediate destruction
        ctx.spawn_logic(logic_obj);

        assert_eq!(world.objects().len(), 0);
        assert_eq!(world.logic_objects().len(), 0);

        world.update(&mut ctx);

        // Player sprite was spawned and kept
        assert_eq!(world.objects().len(), 1);
        assert_eq!(world.count_by_tag("player"), 1);

        // Logic object was spawned then immediately reaped because it was marked destroyed
        assert_eq!(world.logic_objects().len(), 0);
    }

    #[test]
    fn test_sprite_spatial_and_with_data() {
        struct EnemyData {
            hp: i32,
        }

        let mut enemy = Sprite::solid(vec2(0.0, 0.0), vec2(20.0, 20.0), RED)
            .with_data(EnemyData { hp: 50 })
            .update(|obj, _ctx| {
                obj.data.hp -= 10;
                if obj.data.hp <= 0 {
                    obj.destroy();
                }
            });

        assert_eq!(enemy.center(), vec2(10.0, 10.0));
        enemy.set_center(vec2(50.0, 50.0));
        assert_eq!(enemy.position, vec2(40.0, 40.0));

        let circle = enemy.circle();
        assert_eq!(circle.center, vec2(50.0, 50.0));
        assert_eq!(circle.radius, 10.0);

        enemy.look_at(vec2(50.0, 60.0)); // Facing straight down (y+)
        assert!((enemy.rotation - std::f32::consts::FRAC_PI_2).abs() < 0.001);

        let mut ctx = Context::new();
        assert!(!enemy.is_destroyed());
        enemy.run_update(&mut ctx); // hp: 40
        assert!(!enemy.is_destroyed());
        enemy.run_update(&mut ctx); // hp: 30
        enemy.run_update(&mut ctx); // hp: 20
        enemy.run_update(&mut ctx); // hp: 10
        enemy.run_update(&mut ctx); // hp: 0 -> destroyed
        assert!(enemy.is_destroyed());
    }

    #[test]
    fn test_center_and_spatial_on_all_entities() {
        use macroquad::math::Rect;
        use crate::geometry::{Circle, Segment, Capsule};
        use crate::ui::{Button, Panel, ProgressBar, TextField, Slider, Checkbox, TextLog, Text, RichText, VBox, HBox, Grid, Div, Container, Column, Row};

        // 1. Rectangle
        let mut rect = Rectangle::new(vec2(10.0, 20.0), vec2(40.0, 60.0), 0.0, WHITE);
        assert_eq!(rect.center(), vec2(30.0, 50.0));
        rect.set_center(vec2(100.0, 100.0));
        assert_eq!(rect.position, vec2(80.0, 70.0));
        assert_eq!(rect.center(), vec2(100.0, 100.0));
        let rect_builder = Rectangle::simple(vec2(20.0, 20.0), WHITE).with_center(vec2(50.0, 50.0));
        assert_eq!(rect_builder.position, vec2(40.0, 40.0));
        assert_eq!(rect_builder.center(), vec2(50.0, 50.0));
        assert_eq!(rect_builder.rect(), Rect::new(40.0, 40.0, 20.0, 20.0));
        let circle = rect_builder.circle();
        assert_eq!(circle.center, vec2(50.0, 50.0));
        assert_eq!(circle.radius, 10.0);

        // 2. AnimatedSprite
        let mut anim = AnimatedSprite::empty().with_size(vec2(100.0, 100.0)).with_center(vec2(200.0, 200.0));
        assert_eq!(anim.position, vec2(150.0, 150.0));
        assert_eq!(anim.center(), vec2(200.0, 200.0));
        anim.set_center(vec2(0.0, 0.0));
        assert_eq!(anim.position, vec2(-50.0, -50.0));

        // 3. Geometry primitives
        let mut c = Circle::new(vec2(10.0, 10.0), 5.0);
        assert_eq!(c.center(), vec2(10.0, 10.0));
        c.set_center(vec2(20.0, 20.0));
        assert_eq!(c.center(), vec2(20.0, 20.0));
        let c2 = Circle::new(vec2(0.0, 0.0), 10.0).with_center(vec2(30.0, 40.0));
        assert_eq!(c2.center(), vec2(30.0, 40.0));

        let seg = Segment::new(vec2(0.0, 0.0), vec2(10.0, 20.0));
        assert_eq!(seg.center(), vec2(5.0, 10.0));
        assert_eq!(seg.midpoint(), vec2(5.0, 10.0));

        let cap = Capsule::new(vec2(0.0, 0.0), vec2(10.0, 20.0), 2.0);
        assert_eq!(cap.center(), vec2(5.0, 10.0));

        // 4. UI Widgets
        let btn = Button::new("Click").with_size(vec2(100.0, 40.0)).with_center(vec2(150.0, 150.0));
        assert_eq!(btn.center(), vec2(150.0, 150.0));
        assert_eq!(btn.position, vec2(100.0, 130.0));

        let pnl = Panel::new(vec2(0.0, 0.0), vec2(200.0, 100.0)).with_center(vec2(200.0, 200.0));
        assert_eq!(pnl.center(), vec2(200.0, 200.0));
        assert_eq!(pnl.position, vec2(100.0, 150.0));

        let pbar = ProgressBar::new(vec2(0.0, 0.0), vec2(100.0, 20.0), 0.5).with_center(vec2(100.0, 100.0));
        assert_eq!(pbar.center(), vec2(100.0, 100.0));
        assert_eq!(pbar.position, vec2(50.0, 90.0));

        let tf = TextField::new(vec2(0.0, 0.0), vec2(120.0, 30.0), "type").with_center(vec2(100.0, 100.0));
        assert_eq!(tf.center(), vec2(100.0, 100.0));
        assert_eq!(tf.position, vec2(40.0, 85.0));

        let sld = Slider::new(vec2(0.0, 0.0), vec2(100.0, 20.0), 0.0, 1.0, 0.5).with_center(vec2(200.0, 200.0));
        assert_eq!(sld.center(), vec2(200.0, 200.0));

        let chk = Checkbox::new(vec2(0.0, 0.0), vec2(20.0, 20.0), "opt", false).with_center(vec2(50.0, 50.0));
        assert_eq!(chk.center(), vec2(50.0, 50.0));

        let tlog = TextLog::new(vec2(0.0, 0.0), vec2(200.0, 100.0), 16.0, WHITE).with_center(vec2(300.0, 300.0));
        assert_eq!(tlog.center(), vec2(300.0, 300.0));

        let txt = Text::new("Hello", vec2(0.0, 0.0), 20.0, WHITE).with_size(vec2(100.0, 20.0)).with_center(vec2(200.0, 200.0));
        assert_eq!(txt.center(), vec2(200.0, 200.0));

        let rtxt = RichText::new("Hi", vec2(0.0, 0.0), 20.0).with_center(vec2(100.0, 100.0));
        assert_eq!(rtxt.center(), vec2(100.0, 100.0));

        // 5. Layout Containers
        let vbox = VBox::new(vec2(0.0, 0.0), 10.0).with_size(vec2(100.0, 200.0)).with_center(vec2(100.0, 100.0));
        assert_eq!(vbox.center(), vec2(100.0, 100.0));

        let hbox = HBox::new(vec2(0.0, 0.0), 10.0).with_size(vec2(200.0, 100.0)).with_center(vec2(100.0, 100.0));
        assert_eq!(hbox.center(), vec2(100.0, 100.0));

        let grid = Grid::new(vec2(0.0, 0.0), 2, vec2(50.0, 50.0), vec2(10.0, 10.0)).with_center(vec2(100.0, 100.0));
        assert_eq!(grid.center(), vec2(100.0, 100.0));

        let cont = Container::new().with_size(vec2(200.0, 100.0)).with_center(vec2(150.0, 150.0));
        assert_eq!(cont.center(), vec2(150.0, 150.0));

        let col = Column::new().with_size(vec2(100.0, 200.0)).with_center(vec2(100.0, 100.0));
        assert_eq!(col.center(), vec2(100.0, 100.0));

        let row = Row::new().with_size(vec2(200.0, 100.0)).with_center(vec2(100.0, 100.0));
        assert_eq!(row.center(), vec2(100.0, 100.0));

        let div = Div::new().with_size(vec2(100.0, 100.0)).with_center(vec2(50.0, 50.0));
        assert_eq!(div.center(), vec2(50.0, 50.0));

        // 6. Object trait center_pos
        let obj_dyn: Box<dyn Object> = Box::new(rect_builder);
        assert_eq!(obj_dyn.center_pos(), Some(vec2(50.0, 50.0)));
    }

    #[test]
    fn test_camera_visible_rect_and_culling() {
        let mut cam = Camera::new();
        cam.update(0.016);

        let r = cam.visible_world_rect();
        assert_eq!(r.x, -400.0);
        assert_eq!(r.y, -300.0);
        assert_eq!(r.w, 800.0);
        assert_eq!(r.h, 600.0);

        assert!(cam.is_on_screen(vec2(0.0, 0.0), 0.0));
        assert!(cam.is_on_screen(vec2(350.0, 250.0), 0.0));
        assert!(!cam.is_on_screen(vec2(500.0, 500.0), 0.0));
        assert!(cam.is_on_screen(vec2(500.0, 500.0), 200.0));
    }

    #[test]
    fn test_world_find_nearest_and_within_radius() {
        let mut world = World::new();
        world.add(Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), RED).with_tag("enemy")); // center (5, 5)
        world.add(Sprite::solid(vec2(100.0, 100.0), vec2(10.0, 10.0), RED).with_tag("enemy")); // center (105, 105)

        let nearest = world.find_nearest(vec2(10.0, 10.0), "enemy");
        assert!(nearest.is_some());
        assert_eq!(nearest.unwrap().bounds().unwrap().x, 0.0);

        let in_radius = world.find_within_radius(vec2(0.0, 0.0), 20.0);
        assert_eq!(in_radius.len(), 1);

        let in_wide_radius = world.find_within_radius(vec2(0.0, 0.0), 200.0);
        assert_eq!(in_wide_radius.len(), 2);
    }

    #[test]
    fn test_action_map_fluent_builder() {
        let actions = ActionMap::new()
            .with_key("dash", KeyCode::Space)
            .with_mouse("dash", Side::Right);

        assert!(actions.has_action("dash"));
        assert_eq!(actions.keys_for("dash"), &[KeyCode::Space]);
    }

    #[test]
    fn test_logic_run_and_direct_deref() {
        struct WaveStats {
            pub wave: u32,
            pub score: i32,
        }

        let mut logic = Logic::new(WaveStats { wave: 1, score: 0 })
            .with_tag("wave_logic")
            .update(|obj, ctx| {
                obj.wave += 1; // Direct DerefMut access to WaveStats!
                obj.score += 50;
                ctx.state.set_int("wave_count", obj.wave as i64);
            });

        let mut ctx = Context::new();
        logic.run_update(&mut ctx);

        assert_eq!(logic.wave, 2);
        assert_eq!(logic.score, 50);
        assert_eq!(ctx.state.get_int("wave_count"), 2);
    }

    #[test]
    fn test_logic_interval_and_delayed() {
        let mut interval_logic = Logic::interval(1.0, |ctx| {
            ctx.state.increment("ticks", 1);
        });

        let mut delayed_logic = Logic::delayed(2.0, |ctx| {
            ctx.state.set_bool("delayed_done", true);
        });

        let mut ctx = Context::new();
        // 0.5s elapsed (dt = 0.016 * 31.25 = 0.5)
        ctx.time.set_time_scale(31.25);
        interval_logic.run_update(&mut ctx);
        delayed_logic.run_update(&mut ctx);

        assert_eq!(ctx.state.get_int("ticks"), 0);
        assert!(!ctx.state.get_bool("delayed_done"));
        assert!(!delayed_logic.is_destroyed());

        // 0.6s elapsed (dt = 0.016 * 37.5 = 0.6, total 1.1s)
        ctx.time.set_time_scale(37.5);
        interval_logic.run_update(&mut ctx);
        delayed_logic.run_update(&mut ctx);

        assert_eq!(ctx.state.get_int("ticks"), 1);
        assert!(!ctx.state.get_bool("delayed_done"));

        // 1.0s elapsed (dt = 0.016 * 62.5 = 1.0, total 2.1s)
        ctx.time.set_time_scale(62.5);
        interval_logic.run_update(&mut ctx);
        delayed_logic.run_update(&mut ctx);

        assert_eq!(ctx.state.get_int("ticks"), 2);
        assert!(ctx.state.get_bool("delayed_done"));
        assert!(delayed_logic.is_destroyed());
    }

    #[test]
    fn test_logic_until() {
        let mut until_logic = Logic::until(
            |ctx| ctx.state.get_bool("active_flag"),
            |ctx| {
                ctx.state.increment("counter", 1);
            },
        );

        let mut ctx = Context::new();
        ctx.state.set_bool("active_flag", true);

        until_logic.run_update(&mut ctx);
        assert_eq!(ctx.state.get_int("counter"), 1);
        assert!(!until_logic.is_destroyed());

        ctx.state.set_bool("active_flag", false);
        until_logic.run_update(&mut ctx);
        assert!(until_logic.is_destroyed());
    }

    #[test]
    fn test_world_add_logic_fn_and_context_spawn_logic_fn() {
        let mut world = World::new();
        world.add_logic_fn(|ctx| {
            ctx.state.increment("fn_runs", 1);
        });

        let mut ctx = Context::new();
        world.update(&mut ctx);
        assert_eq!(ctx.state.get_int("fn_runs"), 1);

        // Test deferred spawn_logic_fn from within an entity update pass
        world.add_logic_fn(|ctx| {
            ctx.spawn_logic_fn(|ctx| {
                ctx.state.set_bool("spawned_logic_fired", true);
            });
        });

        world.update(&mut ctx);
        // During this frame, spawn_logic_fn was queued and drained at the end
        assert!(!ctx.state.get_bool("spawned_logic_fired"));

        // Next frame, the spawned logic runs
        world.update(&mut ctx);
        assert!(ctx.state.get_bool("spawned_logic_fired"));
    }

    #[test]
    fn test_context_vec2_operations() {
        let mut ctx = Context::new();
        ctx.set_vec2("checkpoint", vec2(320.0, 180.0));

        assert_eq!(ctx.get_vec2("checkpoint"), Some(vec2(320.0, 180.0)));
        assert_eq!(ctx.get_vec2_or("missing", vec2(0.0, 0.0)), vec2(0.0, 0.0));
    }

    #[test]
    fn test_engine_letterbox_color() {
        let engine = Engine::new(Scene::new_empty("Main"))
            .with_letterbox_color(macroquad::color::DARKGRAY);

        assert_eq!(engine.letterbox_color, macroquad::color::DARKGRAY);
    }

    // =======================================================================
    // Rigorous Lifecycle & Architectural Semantics Tests
    // =======================================================================

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct EventX(u32);

    #[test]
    fn test_event_ordering_and_logic_reception() {
        let mut world = World::new();
        let mut ctx = Context::new();

        // Object A emits EventX(1)
        let obj_a = Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE)
            .with_data(())
            .update(|_, ctx| ctx.emit(EventX(1)));

        // Object B emits EventX(2)
        let obj_b = Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE)
            .with_data(())
            .update(|_, ctx| ctx.emit(EventX(2)));

        // Logic layer runs AFTER objects and collects all events in order
        let logic = Logic::run(|ctx| {
            let events = ctx.poll::<EventX>();
            if !events.is_empty() {
                ctx.state.set_int("count", events.len() as i64);
                ctx.state.set_int("first", events[0].0 as i64);
                ctx.state.set_int("second", events[1].0 as i64);
            }
        });

        world.add(obj_a);
        world.add(obj_b);
        world.add_logic(logic);

        world.update(&mut ctx);

        assert_eq!(ctx.state.get_int("count"), 2);
        assert_eq!(ctx.state.get_int("first"), 1);
        assert_eq!(ctx.state.get_int("second"), 2);
    }

    #[test]
    fn test_object_ordering_independence() {
        // Case 1: [A, B] -> Logic receives both events
        let mut world1 = World::new();
        let mut ctx1 = Context::new();

        world1.add(Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE).with_data(()).update(|_, ctx| ctx.emit(EventX(10))));
        world1.add(Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE).with_data(()).update(|_, ctx| ctx.emit(EventX(20))));
        world1.add_logic(Logic::run(|ctx| {
            let sum: u32 = ctx.poll::<EventX>().iter().map(|e| e.0).sum();
            ctx.state.set_int("sum", sum as i64);
        }));

        world1.update(&mut ctx1);
        assert_eq!(ctx1.state.get_int("sum"), 30);

        // Case 2: [B, A] -> Logic receives the exact same total events
        let mut world2 = World::new();
        let mut ctx2 = Context::new();

        world2.add(Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE).with_data(()).update(|_, ctx| ctx.emit(EventX(20))));
        world2.add(Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE).with_data(()).update(|_, ctx| ctx.emit(EventX(10))));
        world2.add_logic(Logic::run(|ctx| {
            let sum: u32 = ctx.poll::<EventX>().iter().map(|e| e.0).sum();
            ctx.state.set_int("sum", sum as i64);
        }));

        world2.update(&mut ctx2);
        assert_eq!(ctx2.state.get_int("sum"), 30);
    }

    #[test]
    fn test_deferred_spawn_semantics() {
        let mut world = World::new();
        let mut ctx = Context::new();

        // Object A spawns Object B during its update pass
        let spawner = Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE)
            .with_data(())
            .update(|_, ctx| {
                if !ctx.state.get_bool("spawned") {
                    ctx.state.set_bool("spawned", true);
                    let spawned_b = Sprite::solid(vec2(10.0, 10.0), vec2(10.0, 10.0), RED)
                        .with_data(())
                        .with_tag("spawned_b")
                        .update(|_, ctx| {
                            ctx.state.increment("b_updates", 1);
                        });
                    ctx.spawn(spawned_b);
                }
            });

        world.add(spawner);

        // Frame 1: Spawner runs, queues B. B does NOT update during Frame 1.
        world.update(&mut ctx);
        assert_eq!(ctx.state.get_int("b_updates"), 0);
        assert_eq!(world.objects().len(), 2); // B is now attached after frame 1 cleanup/drain

        // Frame 2: Both Spawner and B update. B's update counter becomes 1.
        world.update(&mut ctx);
        assert_eq!(ctx.state.get_int("b_updates"), 1);

        // Frame 3: Both update again.
        world.update(&mut ctx);
        assert_eq!(ctx.state.get_int("b_updates"), 2);
    }

    #[test]
    fn test_deferred_destroy_semantics() {
        let mut world = World::new();
        let mut ctx = Context::new();

        let obj = Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE)
            .with_data(())
            .update(|o, ctx| {
                ctx.state.set_bool("pre_destroy", true);
                o.destroy();
                // Verifies execution continues after destroy call in the same pass
                ctx.state.set_bool("post_destroy", true);
            });

        world.add(obj);

        // Frame 1: Object updates, destroys itself, finishes update pass, and gets reaped at end
        world.update(&mut ctx);
        assert!(ctx.state.get_bool("pre_destroy"));
        assert!(ctx.state.get_bool("post_destroy"));
        assert_eq!(world.objects().len(), 0); // Reaped

        // Reset flags for Frame 2
        ctx.state.set_bool("pre_destroy", false);
        ctx.state.set_bool("post_destroy", false);

        // Frame 2: Object is completely absent and does not run
        world.update(&mut ctx);
        assert!(!ctx.state.get_bool("pre_destroy"));
        assert!(!ctx.state.get_bool("post_destroy"));
    }

    #[test]
    fn test_trigger_one_shot_evaluation_pattern() {
        let mut ts = TriggerSystem::new();
        let mut ctx = Context::new();

        // One-shot trigger: fires on step >= 2
        ts.register(Trigger::new(
            |ctx| ctx.state.get_int("step") >= 2,
            |ctx| { ctx.state.increment("fires", 1); },
        ));

        // Sequence of condition values: false, false, true, true, true
        let steps = [0, 1, 2, 3, 4];
        for step in steps {
            ctx.state.set_int("step", step);
            TriggerSystem::update_with_context(ts.triggers_mut(), &mut ctx);
        }

        // Fired exactly ONCE at step == 2
        assert_eq!(ctx.state.get_int("fires"), 1);
    }

    #[test]
    fn test_trigger_repeating_evaluation_pattern() {
        let mut ts = TriggerSystem::new();
        let mut ctx = Context::new();

        // Repeating trigger: fires every frame cond is true
        ts.register(Trigger::new(
            |ctx| ctx.state.get_bool("cond"),
            |ctx| { ctx.state.increment("fires", 1); },
        ).repeating());

        // Sequence of condition values: false, false, true, true, false, true
        let pattern = [false, false, true, true, false, true];
        let mut expected_fires = 0;

        for cond in pattern {
            if cond { expected_fires += 1; }
            ctx.state.set_bool("cond", cond);
            TriggerSystem::update_with_context(ts.triggers_mut(), &mut ctx);
        }

        assert_eq!(ctx.state.get_int("fires"), expected_fires);
        assert_eq!(ctx.state.get_int("fires"), 3);
    }

    #[test]
    fn test_scene_switch_lifecycle_and_state_preservation() {
        let mut ctx = Context::new();

        let scene_a = Scene::new_empty("SceneA")
            .on_exit(|ctx| {
                ctx.state.set_bool("scene_a_exited", true);
            });

        let scene_b = Scene::new_empty("SceneB")
            .on_enter(|ctx| {
                ctx.state.set_bool("scene_b_entered", true);
            });

        let mut mgr = SceneManager::new(vec![scene_a, scene_b]);

        // Register a trigger on Context
        ctx.triggers.register(Trigger::new(
            |ctx| ctx.state.get_bool("trigger_condition"),
            |ctx| { ctx.state.set_bool("trigger_action_fired", true); },
        ));

        // Queue a deferred spawn on Context
        ctx.spawn(Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE).with_tag("carried_over"));

        // Switch to SceneB
        mgr.switch_to("SceneB");
        mgr.update_pending(&mut ctx);

        // 1. on_exit & on_enter executed in proper order
        assert!(ctx.state.get_bool("scene_a_exited"));
        assert!(ctx.state.get_bool("scene_b_entered"));

        // 2. Events & Signals emitted automatically on transition
        let changes = ctx.events.poll::<SceneChanged>();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].from, "SceneA");
        assert_eq!(changes[0].to, "SceneB");
        assert!(ctx.poll_signal("sys:scene_loaded"));
        assert!(ctx.poll_signal("sys:enter_scene_SceneB"));

        // 3. Triggers continue to live on Context and fire across scenes
        ctx.state.set_bool("trigger_condition", true);
        let mut triggers = std::mem::take(&mut ctx.triggers);
        TriggerSystem::update_with_context(triggers.triggers_mut(), &mut ctx);
        ctx.triggers = triggers;
        assert!(ctx.state.get_bool("trigger_action_fired"));

        // 4. Deferred spawn drains into active SceneB's world
        let cur_scene = mgr.get_current_scene();
        cur_scene.world_mut().update(&mut ctx);
        assert!(!cur_scene.world().find_by_tag("carried_over").is_empty());
    }

    #[test]
    fn test_event_draining_between_multiple_logic_objects() {
        let mut world = World::new();
        let mut ctx = Context::new();

        // Emitter
        world.add(Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE).with_data(()).update(|_, ctx| {
            ctx.emit(EventX(777));
        }));

        // Logic A: Polls (consumes/drains) the event
        world.add_logic(Logic::run(|ctx| {
            let events = ctx.poll::<EventX>();
            ctx.state.set_int("logic_a_received", events.len() as i64);
        }));

        // Logic B: Polls the same event channel AFTER Logic A
        world.add_logic(Logic::run(|ctx| {
            let events = ctx.poll::<EventX>();
            ctx.state.set_int("logic_b_received", events.len() as i64);
            ctx.state.set_bool("logic_b_has_events", ctx.events.has_events::<EventX>());
        }));

        world.update(&mut ctx);

        // Logic A drained the channel
        assert_eq!(ctx.state.get_int("logic_a_received"), 1);
        // Logic B received 0 because poll() is a destructive drain
        assert_eq!(ctx.state.get_int("logic_b_received"), 0);
        assert!(!ctx.state.get_bool("logic_b_has_events"));
    }

    #[test]
    fn test_mid_frame_scene_switch_deferred_boundary() {
        let mut ctx = Context::new();

        // Scene 1 contains:
        // - Logic A (calls ctx.switch_scene("GameOver"))
        // - Logic B (located AFTER Logic A in the same scene)
        // - UI entity (Text)
        let scene1 = Scene::new(
            "Game",
            world! {
                objects: [
                    Sprite::solid(vec2(0.0, 0.0), vec2(10.0, 10.0), WHITE)
                ],
                ui: [
                    Text::new("Score", vec2(10.0, 10.0), 16.0, WHITE)
                ],
                logic: [
                    Logic::run(|ctx| {
                        ctx.state.set_bool("logic_a_ran", true);
                        ctx.switch_scene("GameOver");
                    }),
                    Logic::run(|ctx| {
                        // Logic B executes in the same frame after Logic A
                        ctx.state.set_bool("logic_b_ran_in_same_frame", true);
                    }),
                ],
            },
        ).on_exit(|ctx| {
            ctx.state.set_bool("scene1_exit_hook_fired", true);
        });

        // Scene 2 (GameOver)
        let scene2 = Scene::new_empty("GameOver")
            .on_enter(|ctx| {
                ctx.state.set_bool("scene2_enter_hook_fired", true);
            });

        let mut mgr = SceneManager::new(vec![scene1, scene2]);

        // === FRAME 1: Scene 1 updates ===
        // Note: Scene switch request is queued via ctx.switch_scene("GameOver")
        let cur_scene = mgr.get_current_scene();
        cur_scene.world_mut().update(&mut ctx);

        // 1. Both Logic A and Logic B completed in Frame 1 (no mid-frame interruption)
        assert!(ctx.state.get_bool("logic_a_ran"));
        assert!(ctx.state.get_bool("logic_b_ran_in_same_frame"));

        // 2. on_exit / on_enter did NOT fire mid-frame (avoids reentrancy)
        assert!(!ctx.state.get_bool("scene1_exit_hook_fired"));
        assert!(!ctx.state.get_bool("scene2_enter_hook_fired"));

        // === FRAME BOUNDARY (Start of Frame 2 in Engine loop) ===
        if let Some(next_scene) = ctx.pending_scene.take() {
            mgr.switch_to(&next_scene);
        }
        mgr.update_pending(&mut ctx);

        // 3. Scene transition executes cleanly at frame boundary
        assert!(ctx.state.get_bool("scene1_exit_hook_fired"));
        assert!(ctx.state.get_bool("scene2_enter_hook_fired"));
        assert_eq!(mgr.current_scene_index(), 1);

        // 4. Scene 2 receives the SceneChanged event
        let events = ctx.events.poll::<SceneChanged>();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].from, "Game");
        assert_eq!(events[0].to, "GameOver");
    }

    #[test]
    fn test_camera_and_animated_sprite_builders() {
        let cam = Camera::new()
            .with_target(vec2(100.0, 200.0))
            .with_zoom(2.0)
            .with_rotation(0.5);
        assert_eq!(cam.target, vec2(100.0, 200.0));
        assert_eq!(cam.zoom, 2.0);
        assert_eq!(cam.rotation, 0.5);

        let mut anim = AnimatedSprite::empty()
            .with_position(vec2(50.0, 60.0))
            .with_size(vec2(32.0, 32.0))
            .with_fps(24.0);
        assert_eq!(anim.position, vec2(50.0, 60.0));
        assert_eq!(anim.size, vec2(32.0, 32.0));
        assert_eq!(anim.fps, 24.0);

        anim.set_position(vec2(10.0, 20.0));
        anim.set_size(vec2(64.0, 64.0));
        assert_eq!(anim.position, vec2(10.0, 20.0));
        assert_eq!(anim.size, vec2(64.0, 64.0));
    }

    #[test]
    fn test_tween_and_tween_vec2_extended_methods() {
        let mut t = Tween::new(0.0, 100.0, 1.0, Easing::Linear);
        assert!(!t.is_finished());
        t.tick(0.5);
        assert_eq!(t.progress(), 0.5);
        t.tick(0.5);
        assert!(t.is_finished());
        t.reverse();
        assert_eq!(t.start, 100.0);
        assert_eq!(t.end, 0.0);
        assert!(!t.is_finished());

        let mut tv = TweenVec2::new(vec2(0.0, 0.0), vec2(100.0, 200.0), 1.0, Easing::Linear);
        assert!(!tv.is_finished());
        tv.tick(0.5);
        assert_eq!(tv.progress(), 0.5);
        tv.tick(0.5);
        assert!(tv.is_finished());
        tv.reverse();
        assert_eq!(tv.value(), vec2(100.0, 200.0));
        assert!(!tv.is_finished());
    }

    #[test]
    fn test_context_facade_and_state_store_consistency() {
        let mut ctx = Context::new();
        ctx.set_flag("game_active", true);
        ctx.set_int("score", 500);
        ctx.set_float("health", 95.5);
        ctx.set_state_text("player", "Hero");

        assert!(ctx.flag("game_active"));
        assert_eq!(ctx.get_int("score"), 500);
        assert_eq!(ctx.get_float("health"), 95.5);
        assert_eq!(ctx.get_state_text("player"), "Hero");

        // StateStore options and defaults
        assert_eq!(ctx.state.get_bool_opt("game_active"), Some(true));
        assert_eq!(ctx.state.get_bool_opt("non_existent"), None);
        assert_eq!(ctx.state.get_int_opt("score"), Some(500));
        assert_eq!(ctx.state.get_int_opt("non_existent"), None);
        assert_eq!(ctx.state.get_float_opt("health"), Some(95.5));
        assert_eq!(ctx.state.get_float_opt("non_existent"), None);
        assert_eq!(ctx.state.get_text_opt("player"), Some("Hero"));
        assert_eq!(ctx.state.get_text_opt("non_existent"), None);
        assert_eq!(ctx.state.get_text_or("non_existent", "DefaultName"), "DefaultName");

        // Time scaled & raw delta
        assert_eq!(ctx.time.deltatime(), 0.016);
        assert_eq!(ctx.time.raw_deltatime(), 0.016);

        // Context emit event shorthand
        #[derive(Clone, Debug, PartialEq, Eq)]
        struct LevelLoaded(u32);
        ctx.emit(LevelLoaded(1));
        let polled = ctx.events.poll::<LevelLoaded>();
        assert_eq!(polled, vec![LevelLoaded(1)]);
    }

    #[test]
    fn test_engine_global_logic_and_builder() {
        let scene1 = Scene::new_empty("Menu");
        let scene2 = Scene::new_empty("Game");

        let mut engine = Engine::empty()
            .with_scene(scene1)
            .with_scene(scene2)
            .on_update(|ctx| {
                let count = ctx.state.get_int("global_ticks");
                ctx.state.set_int("global_ticks", count + 1);
            });

        assert_eq!(engine.scene_manager.scenes().len(), 2);
        assert_eq!(engine.global_logic.len(), 1);

        // Simulate frame execution of global logic
        for logic in &mut engine.global_logic {
            logic(&mut engine.ctx);
        }
        assert_eq!(engine.ctx.state.get_int("global_ticks"), 1);

        for logic in &mut engine.global_logic {
            logic(&mut engine.ctx);
        }
        assert_eq!(engine.ctx.state.get_int("global_ticks"), 2);
    }

    #[test]
    fn test_enum_based_scenes() {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum GameScene {
            Menu,
            Gameplay,
            GameOver,
        }

        impl From<GameScene> for String {
            fn from(scene: GameScene) -> Self {
                match scene {
                    GameScene::Menu => "Menu".into(),
                    GameScene::Gameplay => "Gameplay".into(),
                    GameScene::GameOver => "GameOver".into(),
                }
            }
        }

        impl std::str::FromStr for GameScene {
            type Err = ();
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    "Menu" => Ok(GameScene::Menu),
                    "Gameplay" => Ok(GameScene::Gameplay),
                    "GameOver" => Ok(GameScene::GameOver),
                    _ => Err(()),
                }
            }
        }

        let mut engine = Engine::empty()
            .with_scene(Scene::new_empty(GameScene::Menu))
            .with_scene(Scene::new_empty(GameScene::Gameplay))
            .with_scene(Scene::new_empty(GameScene::GameOver));

        assert_eq!(engine.scene_manager.scenes().len(), 3);
        assert_eq!(engine.scene_manager.scenes()[0].name(), "Menu");
        assert_eq!(engine.scene_manager.scenes()[1].name(), "Gameplay");
        assert_eq!(engine.scene_manager.scenes()[2].name(), "GameOver");

        // Initial scene name in ctx
        assert_eq!(engine.ctx.current_scene(), "Menu");
        assert!(engine.ctx.is_scene("Menu"));
        assert_eq!(engine.ctx.current_scene_as::<GameScene>(), Some(GameScene::Menu));

        // Switching scene using enum
        engine.ctx.switch_scene(GameScene::Gameplay);
        assert_eq!(engine.ctx.pending_scene, Some("Gameplay".to_string()));

        // Process switch
        if let Some(next) = engine.ctx.pending_scene.take() {
            engine.scene_manager.switch_to(&next);
        }
        engine.scene_manager.update_pending(&mut engine.ctx);

        assert_eq!(engine.ctx.current_scene(), "Gameplay");
        assert!(engine.ctx.is_scene("Gameplay"));
        assert_eq!(engine.ctx.current_scene_as::<GameScene>(), Some(GameScene::Gameplay));
    }

    #[test]
    fn test_game_scene_ioc_initial_on_enter_and_fixed_timestep() {
        struct Unit {
            hp: i32,
        }

        struct ArenaApp {
            units: Pool<Unit>,
            entered: bool,
            fixed_ticks: u32,
            update_ticks: u32,
        }

        impl GameScene for ArenaApp {
            fn on_enter(&mut self, ctx: &mut Context) {
                self.entered = true;
                let a = self.units.insert(Unit { hp: 100 });
                let b = self.units.insert(Unit { hp: 80 });
                if let Some((ua, ub)) = self.units.get_pair_mut(a, b) {
                    ua.hp -= 10;
                    ub.hp -= 20;
                }
                ctx.set_flag("app_entered", true);
            }

            fn fixed_update(&mut self, ctx: &mut Context, _dt: f32) {
                self.fixed_ticks += 1;
                ctx.increment("fixed_ticks", 1);
            }

            fn update(&mut self, ctx: &mut Context) {
                self.update_ticks += 1;
                ctx.increment("update_ticks", 1);
            }
        }

        let mut engine = Engine::new_app(
            "Arena",
            ArenaApp {
                units: Pool::new(),
                entered: false,
                fixed_ticks: 0,
                update_ticks: 0,
            },
        )
        .with_fixed_timestep(60.0); // 1/60s = 0.0166s; test dt = 0.016s

        // First frame fires initial on_enter + update
        engine.update_frame();
        assert!(engine.ctx.flag("app_entered"));
        assert_eq!(engine.ctx.get_int("update_ticks"), 1);
        assert_eq!(engine.ctx.get_int("fixed_ticks"), 0);

        // Second frame accumulates 0.032s >= 0.0166s -> fires 1 fixed tick
        engine.update_frame();
        assert_eq!(engine.ctx.get_int("update_ticks"), 2);
        assert_eq!(engine.ctx.get_int("fixed_ticks"), 1);
    }

    #[test]
    fn test_trigger_registered_inside_action_is_preserved() {
        let mut world = World::new();
        let mut ctx = Context::new();

        ctx.triggers.register(Trigger::new(
            |ctx| !ctx.flag("phase1_done"),
            |ctx| {
                ctx.set_flag("phase1_done", true);
                ctx.triggers.register(Trigger::new(
                    |ctx| ctx.flag("phase1_done"),
                    |ctx| {
                        ctx.set_flag("phase2_done", true);
                    },
                ));
            },
        ));

        world.update(&mut ctx);
        assert!(ctx.flag("phase1_done"));
        assert!(!ctx.flag("phase2_done"));

        world.update(&mut ctx);
        assert!(ctx.flag("phase2_done"));
    }

    #[test]
    fn test_event_bus_read_and_double_buffer_auto_expire() {
        #[derive(Clone, Debug, PartialEq, Eq)]
        struct Ping(u32);

        let mut bus = EventBus::new();
        bus.emit(Ping(1));

        // Multiple readers see the same event without draining
        assert_eq!(bus.read::<Ping>().count(), 1);
        assert_eq!(bus.read::<Ping>().count(), 1);

        // Survives one buffer rotation (available next frame)
        bus.advance_frame();
        assert!(bus.has_events::<Ping>());
        assert_eq!(bus.read::<Ping>().next(), Some(&Ping(1)));

        // Dropped automatically after the second rotation (no leak!)
        bus.advance_frame();
        assert!(!bus.has_events::<Ping>());
        assert_eq!(bus.read::<Ping>().count(), 0);
    }

    #[test]
    fn test_behavior_delegates_bounds_and_skips_inactive_update() {
        let sprite = Sprite::solid(vec2(10.0, 20.0), vec2(30.0, 40.0), RED);
        let obj = Behavior::new(sprite, 0_i32)
            .with_tag("enemy")
            .deactivated()
            .update(|b, _ctx| {
                b.data += 1;
            });

        assert_eq!(obj.bounds(), Some(macroquad::math::Rect::new(10.0, 20.0, 30.0, 40.0)));
        assert_eq!(obj.center_pos(), Some(vec2(25.0, 40.0)));

        let mut world = World::new();
        let mut ctx = Context::new();
        world.add(obj);
        world.update(&mut ctx);

        let found = world.find_typed::<Behavior<Sprite, i32>>().unwrap();
        assert_eq!(found.data, 0); // Inactive behavior did not run update!
        assert_eq!(world.count_by_tag("enemy"), 1);
        assert!(world.find_nearest(vec2(25.0, 40.0), "enemy").is_some());
    }

    #[test]
    fn test_deferred_set_ui_text_and_nested_count() {
        let mut world = World::new();
        let mut ctx = Context::new();

        let ui = VBox::new(vec2(0.0, 0.0), 4.0)
            .with_align(LayoutAlign::Center)
            .with_child(Text::new("old", vec2(0.0, 0.0), 16.0, WHITE).with_tag("lbl"))
            .with_child(Rectangle::simple(vec2(200.0, 40.0), RED));

        world.add_ui(ui);
        assert_eq!(world.count_ui_by_tag("lbl"), 1);

        ctx.set_ui_text("lbl", "updated");
        world.update(&mut ctx);
        assert_eq!(world.get_ui_text("lbl"), Some("updated".to_string()));
    }

    #[test]
    fn test_vbox_center_align_uses_computed_max_width() {
        let vbox = VBox::new(vec2(10.0, 0.0), 0.0)
            .with_align(LayoutAlign::Center)
            .with_child(Button::new("Small").with_size(vec2(40.0, 20.0)))
            .with_child(Button::new("Wide").with_size(vec2(100.0, 20.0)));

        // Small (40px) centered inside max_w (100px) starting at x=10 => x = 10 + 30 = 40
        assert_eq!(vbox.children[0].bounds().unwrap().x, 40.0);
        assert_eq!(vbox.children[1].bounds().unwrap().x, 10.0);
    }
}
