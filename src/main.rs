use bevy::prelude::*;
use bevy_mod_scripting::prelude::*;
use bevy_mod_scripting::core::commands::RemoveStaticScript;

callback_labels!(
    OnTest => "test",
    OnTest2 => "test2",
);

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_plugins(BMSPlugin);


    app.add_systems(Startup, setup);
    app.add_systems(
        Startup,
        event_handler::<OnTest, LuaScriptingPlugin>.after(setup),
    );
    app.add_systems(FixedUpdate, fixed_update);
    app.add_systems(
        FixedUpdate,
        event_handler::<OnTest2, LuaScriptingPlugin>.after(fixed_update),
    );

    app.run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut events: EventWriter<ScriptCallbackEvent>
) {
    let handle = asset_server.load("test.luau");
    commands.queue(AddStaticScript::new(handle.clone()));
    commands.queue(RemoveStaticScript::new(handle.clone()));
    events.write(ScriptCallbackEvent::new_for_all_scripts(
        OnTest,
        vec![],
    ));
}

fn fixed_update(mut events: EventWriter<ScriptCallbackEvent>) {
    events.write(ScriptCallbackEvent::new_for_all_scripts(
        OnTest2,
        vec![],
    ));
}
