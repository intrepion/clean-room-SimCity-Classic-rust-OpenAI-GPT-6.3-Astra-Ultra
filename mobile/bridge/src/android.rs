use jni::{
    EnvUnowned,
    errors::ThrowRuntimeExAndDefault,
    objects::{JByteArray, JObject, JString},
};

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_ebbstreet_game_Native_command<'a>(
    mut env: EnvUnowned<'a>,
    _this: JObject<'a>,
    input: JString<'a>,
) -> JString<'a> {
    env.with_env(|env| env.new_string(super::command(&input.to_string())))
        .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_ebbstreet_game_Native_rgba<'a>(
    mut env: EnvUnowned<'a>,
    _this: JObject<'a>,
) -> JByteArray<'a> {
    env.with_env(|env| match super::frame() {
        Some(bytes) => env.byte_array_from_slice(&bytes),
        None => Ok(JByteArray::null()),
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}
