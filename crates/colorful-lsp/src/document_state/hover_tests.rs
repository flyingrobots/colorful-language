//! Control the interval between accepting an edit and publishing its analysis.
use super::{
    AnalysisPublisher, DocumentFormat, DocumentStore, Position, TextDocumentContentChangeEvent,
    Url, MAX_DOCUMENT_BYTES,
};
use std::{sync::Arc, time::Duration};

#[tokio::test(start_paused = true)]
async fn only_newer_edits_invalidate_hover_before_debounce() {
    let store = DocumentStore::new(
        Arc::new(|text, format, _| {
            colorful_lsp::analyze_document_for_format(
                &text,
                format,
                &colorful_parse::ProseParser::new(),
                &crate::default_annotator(),
                &colorful_lint::ProseLinter::new(),
            )
            .expect("valid fixture")
        }),
        Duration::from_secs(1),
        MAX_DOCUMENT_BYTES,
    );
    let uri = Url::parse("file:///versions.txt").unwrap();
    let publish: AnalysisPublisher = Arc::new(|_| Box::pin(async {}));
    store
        .open(
            uri.clone(),
            "“Run!” shouted the guard.",
            7,
            DocumentFormat::PlainText,
            Arc::clone(&publish),
        )
        .await;
    let accepted = store.semantic_tokens(&uri).await.unwrap();
    let position = Position::new(0, 1);
    let reading = store.hover(&uri, position).expect("accepted hover");
    let replacement = || {
        vec![TextDocumentContentChangeEvent {
            range: None,
            range_length: None,
            text: "42".into(),
        }]
    };

    store
        .change(&uri, 6, replacement(), Arc::clone(&publish))
        .await;
    store
        .change(&uri, 7, replacement(), Arc::clone(&publish))
        .await;
    assert_eq!(store.hover(&uri, position), Some(reading));
    assert_eq!(store.semantic_tokens(&uri).await, Some(accepted));

    store.change(&uri, 8, replacement(), publish).await;
    assert_eq!(store.hover(&uri, position), None);
    assert_eq!(store.metrics().computations_started, 1);
}
