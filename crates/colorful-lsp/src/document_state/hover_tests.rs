//! Control the interval between accepting an edit and publishing its analysis.
use super::{
    AnalysisPublisher, DocumentFormat, DocumentStore, Position, TextDocumentContentChangeEvent,
    Url, MAX_DOCUMENT_BYTES,
};
use std::{future::Future, pin::Pin, sync::Arc, time::Duration};
use tokio::sync::Notify;
use tower_lsp::lsp_types::{HoverContents, MarkupContent, MarkupKind};

fn hover_store() -> DocumentStore {
    DocumentStore::new(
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
    )
}

#[tokio::test(start_paused = true)]
async fn only_newer_edits_invalidate_hover_before_debounce() {
    let store = hover_store();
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

async fn open_with_blocked_diagnostics(store: &DocumentStore, uri: &Url) -> Arc<Notify> {
    let release = Arc::new(Notify::new());
    let gate = Arc::clone(&release);
    store
        .open(
            uri.clone(),
            "“Run!” shouted the guard.",
            7,
            DocumentFormat::PlainText,
            Arc::new(move |_| {
                let gate = Arc::clone(&gate);
                Box::pin(async move { gate.notified().await })
            }),
        )
        .await;
    // The cache becomes visible before the publisher releases the document.
    store.semantic_tokens(uri).await.unwrap();
    release
}

async fn check_queued_hover(
    store: &DocumentStore,
    uri: &Url,
    operation: impl Future<Output = ()>,
    release: Arc<Notify>,
) {
    tokio::pin!(operation);
    // Poll once to enqueue the operation before requesting hover.
    tokio::select! {
        biased;
        () = &mut operation => panic!("operation bypassed the blocked publisher"),
        () = std::future::ready(()) => {}
    }
    assert_eq!(store.hover(uri, Position::new(0, 1)), None);
    release.notify_one();
    operation.await;
}

#[tokio::test(start_paused = true)]
async fn hover_cannot_overtake_an_edit_queued_behind_diagnostics() {
    let store = hover_store();
    let uri = Url::parse("file:///queued-edit.txt").unwrap();
    let release = open_with_blocked_diagnostics(&store, &uri).await;
    let replacement = vec![TextDocumentContentChangeEvent {
        range: None,
        range_length: None,
        text: "42".into(),
    }];
    let edit = store.change(&uri, 8, replacement, Arc::new(|_| Box::pin(async {})));
    check_queued_hover(&store, &uri, edit, release).await;

    store.semantic_tokens(&uri).await.unwrap();
    assert_eq!(
        store.hover(&uri, Position::new(0, 1)).unwrap().contents,
        HoverContents::Markup(MarkupContent {
            kind: MarkupKind::PlainText,
            value: "Number".into(),
        })
    );
}

#[tokio::test(start_paused = true)]
async fn hover_cannot_overtake_a_close_queued_behind_diagnostics() {
    let store = hover_store();
    let uri = Url::parse("file:///queued-close.txt").unwrap();
    let release = open_with_blocked_diagnostics(&store, &uri).await;
    check_queued_hover(&store, &uri, store.close(&uri, async {}), release).await;
    assert_eq!(store.hover(&uri, Position::new(0, 1)), None);
    assert_eq!(store.metrics().active_documents, 0);
}

async fn enqueue(operation: Pin<&mut impl Future<Output = ()>>) {
    tokio::select! {
        biased;
        () = operation => panic!("operation bypassed the blocked publisher"),
        () = std::future::ready(()) => {}
    }
}

async fn reopen_with_waiter(
    store: &DocumentStore,
    uri: &Url,
    publish: AnalysisPublisher,
    waiter: Pin<&mut impl Future<Output = ()>>,
) {
    let release = open_with_blocked_diagnostics(store, uri).await;
    let close = store.close(uri, async {});
    let reopen = store.open(
        uri.clone(),
        "“Run!” shouted the guard.",
        1,
        DocumentFormat::PlainText,
        publish,
    );
    tokio::pin!(close, reopen);
    enqueue(close.as_mut()).await;
    enqueue(reopen.as_mut()).await;
    enqueue(waiter).await;
    release.notify_one();
    close.await;
    reopen.await;
}

#[tokio::test(start_paused = true)]
async fn queued_reopen_applies_the_following_edit_to_the_new_version_sequence() {
    let store = hover_store();
    let uri = Url::parse("file:///reopen-edit.txt").unwrap();
    let (sent, mut versions) = tokio::sync::mpsc::unbounded_channel();
    let publish: AnalysisPublisher = Arc::new(move |analysis| {
        sent.send(analysis.version()).unwrap();
        Box::pin(async {})
    });
    let changes = vec![TextDocumentContentChangeEvent {
        range: None,
        range_length: None,
        text: "42".into(),
    }];
    let edit = store.change(&uri, 2, changes, Arc::clone(&publish));
    tokio::pin!(edit);
    reopen_with_waiter(&store, &uri, publish, edit.as_mut()).await;
    edit.await;

    store.semantic_tokens(&uri).await.unwrap();
    assert_eq!(
        store.hover(&uri, Position::new(0, 1)).unwrap().contents,
        HoverContents::Markup(MarkupContent {
            kind: MarkupKind::PlainText,
            value: "Number".into(),
        })
    );
    assert_eq!(versions.try_recv(), Ok(2));
    assert!(versions.is_empty());
}

#[tokio::test(start_paused = true)]
async fn queued_reopen_reserves_the_next_publication_turn_for_a_waiting_close() {
    let store = hover_store();
    let uri = Url::parse("file:///reopen-close.txt").unwrap();
    let publish: AnalysisPublisher = Arc::new(|_| Box::pin(async {}));
    let close = store.close(&uri, async {});
    tokio::pin!(close);
    reopen_with_waiter(&store, &uri, publish, close.as_mut()).await;

    // Probe the same permit a new publisher needs, before resuming close.
    let gate = Arc::clone(&store.documents.get(&uri).unwrap().publication_gate);
    assert!(gate.try_lock().is_err(), "publication can bypass close");
    close.await;
    assert_eq!(store.metrics().active_documents, 0);
    assert_eq!(store.hover(&uri, Position::new(0, 1)), None);
}

#[tokio::test(start_paused = true)]
async fn clearing_diagnostics_orders_reopen_and_edit_only_for_the_closed_uri() {
    let store = hover_store();
    let uri = Url::parse("file:///clearing.txt").unwrap();
    let other = Url::parse("file:///independent.txt").unwrap();
    let publish: AnalysisPublisher = Arc::new(|_| Box::pin(async {}));
    let open = |uri, version| {
        store.open(
            uri,
            "“Run!” shouted the guard.",
            version,
            DocumentFormat::PlainText,
            Arc::clone(&publish),
        )
    };
    open(uri.clone(), 7).await;
    store.semantic_tokens(&uri).await.unwrap();

    let release = Notify::new();
    let close = store.close(&uri, release.notified());
    let reopen = open(uri.clone(), 1);
    let changes = vec![TextDocumentContentChangeEvent {
        range: None,
        range_length: None,
        text: "42".into(),
    }];
    let edit = store.change(&uri, 2, changes, Arc::clone(&publish));
    tokio::pin!(close, reopen, edit);
    enqueue(close.as_mut()).await;
    assert_eq!(store.metrics().active_documents, 0);
    enqueue(reopen.as_mut()).await;
    enqueue(edit.as_mut()).await;
    tokio::select! {
        biased;
        () = open(other.clone(), 1) => {}
        () = std::future::ready(()) => panic!("unrelated URI blocked by close"),
    }
    store.semantic_tokens(&other).await.unwrap();
    assert!(store.hover(&other, Position::new(0, 1)).is_some());
    assert_eq!(store.hover(&uri, Position::new(0, 1)), None);

    release.notify_one();
    close.await;
    reopen.await;
    edit.await;
    assert_eq!(store.semantic_tokens(&uri).await.unwrap().generation(), 2);
    assert_eq!(store.metrics().active_documents, 2);
}

#[tokio::test(start_paused = true)]
async fn reopening_and_closing_a_uri_retire_its_previous_analysis() {
    let store = hover_store();
    let uri = Url::parse("file:///reopened.txt").unwrap();
    let publish: AnalysisPublisher = Arc::new(|_| Box::pin(async {}));
    let position = Position::new(0, 1);

    store
        .open(
            uri.clone(),
            "“42” is a numeral.",
            7,
            DocumentFormat::PlainText,
            Arc::clone(&publish),
        )
        .await;
    store.semantic_tokens(&uri).await.unwrap();
    let before = store.hover(&uri, position).unwrap();
    store
        .open(
            uri.clone(),
            "“Run!” shouted the guard.",
            1,
            DocumentFormat::PlainText,
            Arc::clone(&publish),
        )
        .await;
    store.semantic_tokens(&uri).await.unwrap();
    assert_ne!(store.hover(&uri, position).unwrap(), before);

    let replacement = vec![TextDocumentContentChangeEvent {
        range: None,
        range_length: None,
        text: "42".into(),
    }];
    store
        .change(&uri, 2, replacement.clone(), Arc::clone(&publish))
        .await;
    // Poll the token request first so close must wake an existing waiter.
    let (pending, ()) =
        tokio::join!(biased; store.semantic_tokens(&uri), store.close(&uri, async {}));
    assert_eq!(pending, None);
    store.change(&uri, 3, replacement, publish).await;
    store.close(&uri, async {}).await;
    assert_eq!(store.hover(&uri, position), None);
    assert_eq!(store.metrics().active_documents, 0);
    assert_eq!(store.metrics().computations_started, 2);
}
