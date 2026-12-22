//! The notes a task is told of, read from the project: every doc of every node in the tree, on the node it is attached to (`docs/29-tasks/model/09` §2,
//! §3; `build/03` TK4). The core already knows them (`userdata`, the tags of 21 C16); this is the one place that gives them to `tasks::told` as a
//! [`ListNotes`], with the files of each task's folder beside them.
//!
//! One pass over the tree reads only the nodes that have docs. The walk up the folders is `tasks::told`'s and is by path, so a folder with no note and no
//! ID of its own is only a step on the way.

use crate::cli::nodes::docs_by_id;
use crate::index::Node;
use crate::project::Project;
use crate::tasks::address::Address;
use crate::tasks::plan::Plan;
use crate::tasks::store::Store;
use crate::tasks::told::{ListNotes, Note};
use vnoc_domain::NodeId;

/// Every note of the project, and the documents of every task of the plan: the `.md` files of its folder, and the ones its `[[doc]]` lines name.
pub fn load(project: &Project, tree: &Node, plan: &Plan, store: &Store) -> ListNotes {
    let mut notes = load_nodes(project, tree);
    for id in plan.depth_first() {
        let named: Vec<String> = plan
            .task(&id)
            .map(|n| n.file.docs.iter().filter_map(|d| d.file.clone()).collect())
            .unwrap_or_default();
        notes.push_files(&id, store.read_files(&id, &named));
        // a document that is a `path` of the repository is named, never printed: its size is what `show --size` says of it
        for doc in plan.task(&id).map(|n| n.file.docs.as_slice()).unwrap_or_default() {
            let Some(path) = &doc.path else { continue };
            let path = match plan.task(&id).and_then(|n| n.file.home.as_deref()) {
                Some(home) => format!("{}/{path}", home.trim_end_matches('/')),
                None => path.clone(),
            };
            if let Ok(bytes) = std::fs::read(project.git_root().join(&path)) {
                notes.push_repo_file(&path, String::from_utf8_lossy(&bytes).chars().count());
            }
        }
    }
    notes
}

/// The notes on the nodes of the project, with no task: what `vnoc show <node> --rules` walks.
pub fn load_nodes(project: &Project, tree: &Node) -> ListNotes {
    let mut notes = ListNotes::new();
    walk(project, tree, &mut notes);
    notes
}

fn walk(project: &Project, node: &Node, notes: &mut ListNotes) {
    let at = node.location();
    // the opened folder itself is `.`: the root's notes are TK4b's
    if node.docs > 0
        && at != "."
        && let (Some(id), Ok(address)) = (
            node.node_id
                .as_deref()
                .and_then(|id| NodeId::parse(id).ok()),
            Address::parse(&at),
        )
    {
        for doc in docs_by_id(project, &id) {
            let Ok(text) = std::fs::read_to_string(&doc.abs) else {
                continue;
            };
            let mut note = Note::from_markdown(&text, doc.file.trim_end_matches(".md"));
            // the core's tags are lower-cased and read the same way everywhere
            note.tags = doc.tags.clone();
            notes.push(address.clone(), note);
        }
    }
    for child in &node.children {
        walk(project, child, notes);
    }
}
