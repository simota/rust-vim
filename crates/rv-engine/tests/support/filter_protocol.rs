use rv_engine::{Editor, Effect, Event};
pub fn complete(editor: &mut Editor, effects: Vec<Effect>) -> Vec<Effect> {
    let [Effect::PrepareFilter { request, filter }] = effects.as_slice() else {
        return effects;
    };
    let id = *request;
    assert!(matches!(filter.as_ref(), Effect::RunFilter { request, .. } if *request == id));
    assert!(editor.filter_request_is_pending(id));
    let effects = editor.handle(Event::FilterPrepared {
        request: id,
        result: Ok(()),
    });
    assert!(matches!(effects.as_slice(), [Effect::RunFilter { request, .. }] if *request == id));
    effects
}
