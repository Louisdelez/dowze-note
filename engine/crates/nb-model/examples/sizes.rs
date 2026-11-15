//! Affiche la taille mémoire des principaux types (suivi de l'empreinte du journal et de l'état).

use nb_model::prelude::*;
fn main() {
    println!("Entity {}", std::mem::size_of::<Entity>());
    println!("EntityBody {}", std::mem::size_of::<EntityBody>());
    println!("InkEntity {}", std::mem::size_of::<InkEntity>());
    println!("InkState {}", std::mem::size_of::<InkState>());
    println!("BlockEntity {}", std::mem::size_of::<BlockEntity>());
    println!("ShapeState {}", std::mem::size_of::<ShapeState>());
    println!("ConnectorState {}", std::mem::size_of::<ConnectorState>());
    println!("RecordingState {}", std::mem::size_of::<RecordingState>());
    println!("CommentState {}", std::mem::size_of::<CommentState>());
    println!("PlacementState {}", std::mem::size_of::<PlacementState>());
    println!("Op {}", std::mem::size_of::<Op>());
    println!("Payload {}", std::mem::size_of::<Payload>());
}
