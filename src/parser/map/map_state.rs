use std::fmt;

use crate::parser::traits::StateMachine;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrimitiveKind {
    Sphere,
    Plane,
    Cylinder,
    Cone,
    Cube,
    SmoothTriangle,
    Triangle,
    Obj,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    // Root-level blocks
    Camera,
    Lights,
    Materials,
    Objects,
    // Nested blocks
    Light,
    Material,
    Pattern,
    PatternKind(PatternKind),
    Group,
    Object,
    Primitive(PrimitiveKind),
}

impl BlockKind {
    pub fn from_ident(s: &str) -> Option<Self> {
        match s {
            // root
            "camera" => Some(BlockKind::Camera),
            "lights" => Some(BlockKind::Lights),
            "materials" => Some(BlockKind::Materials),
            "objects" => Some(BlockKind::Objects),
            // nested
            "light" => Some(BlockKind::Light),
            "material" => Some(BlockKind::Material),
            "pattern" => Some(BlockKind::Pattern),
            // pattern kinds
            "solid" => Some(BlockKind::PatternKind(PatternKind::Solid)),
            "stripe" => Some(BlockKind::PatternKind(PatternKind::Stripe)),
            "gradient" => Some(BlockKind::PatternKind(PatternKind::Gradient)),
            "ring" => Some(BlockKind::PatternKind(PatternKind::Ring)),
            "checker" => Some(BlockKind::PatternKind(PatternKind::Checker)),
            "radial_gradient" => Some(BlockKind::PatternKind(PatternKind::RadialGradient)),
            "blended" => Some(BlockKind::PatternKind(PatternKind::Blended)),
            "perlin_noise" => Some(BlockKind::PatternKind(PatternKind::PerlinNoise)),
            "outline" => Some(BlockKind::PatternKind(PatternKind::Outline)),
            "group" => Some(BlockKind::Group),
            "object" => Some(BlockKind::Object),
            // primitives
            "sphere" => Some(BlockKind::Primitive(PrimitiveKind::Sphere)),
            "plane" => Some(BlockKind::Primitive(PrimitiveKind::Plane)),
            "cylinder" => Some(BlockKind::Primitive(PrimitiveKind::Cylinder)),
            "cone" => Some(BlockKind::Primitive(PrimitiveKind::Cone)),
            "cube" => Some(BlockKind::Primitive(PrimitiveKind::Cube)),
            "smooth_triangle" => Some(BlockKind::Primitive(PrimitiveKind::SmoothTriangle)),
            "triangle" => Some(BlockKind::Primitive(PrimitiveKind::Triangle)),
            "obj" => Some(BlockKind::Primitive(PrimitiveKind::Obj)),
            _ => None,
        }
    }
}

/// The state is either Root or inside a specific block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapState {
    Root,
    In(BlockKind),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternKind {
    Solid,
    Stripe,
    Gradient,
    Ring,
    Checker,
    RadialGradient,
    Blended,
    PerlinNoise,
    Outline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapEvent {
    BlockStart(BlockKind),
    BlockEnd,
}

/// Optional outputs on state changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapOutput {
    Entered(BlockKind),
    Exited(Option<BlockKind>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapStateError {
    UnexpectedBlockAtRoot { found: BlockKind },
    UnexpectedChild { parent: MapState, child: BlockKind },
    UnexpectedEndAtRoot,
}

impl fmt::Display for MapStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapStateError::UnexpectedBlockAtRoot { found } => {
                write!(f, "Unexpected block at root: {:?}", found)
            }
            MapStateError::UnexpectedChild { parent, child } => {
                write!(f, "Block {:?} cannot contain {:?}", parent, child)
            }
            MapStateError::UnexpectedEndAtRoot => write!(f, "Unexpected '}}' at root"),
        }
    }
}

pub struct MapStateMachine {
    state: MapState,
    stack: Vec<MapState>,
}

impl Default for MapStateMachine {
    fn default() -> Self {
        Self {
            state: MapState::Root,
            stack: Vec::new(),
        }
    }
}

impl MapStateMachine {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    fn push(&mut self, s: MapState) {
        let prev = std::mem::replace(&mut self.state, s);
        self.stack.push(prev);
    }

    #[inline]
    fn pop(&mut self) -> Result<(), MapStateError> {
        if let Some(prev) = self.stack.pop() {
            self.state = prev;
            Ok(())
        } else {
            Err(MapStateError::UnexpectedEndAtRoot)
        }
    }

    /// Returns true if `child` is a valid immediate child of `parent`.
    pub fn can_enter(parent: &MapState, child: &BlockKind) -> bool {
        use BlockKind::*;
        match parent {
            MapState::Root => matches!(child, Camera | Lights | Materials | Objects),
            MapState::In(Camera) => false, // attributes only
            MapState::In(Lights) => matches!(child, Light),
            MapState::In(Light) => false, // attributes only
            MapState::In(Materials) => matches!(child, Material),
            MapState::In(Material) => matches!(child, Pattern),
            // pattern block can contain a single pattern kind block
            MapState::In(Pattern) => matches!(child, PatternKind(_)),
            // pattern kind blocks can contain nested pattern kinds (subpatterns)
            MapState::In(PatternKind(_)) => matches!(child, PatternKind(_)),
            MapState::In(Objects) => matches!(
                child,
                Group
                    | Object
                    | Primitive(PrimitiveKind::Sphere)
                    | Primitive(PrimitiveKind::Plane)
                    | Primitive(PrimitiveKind::Cylinder)
                    | Primitive(PrimitiveKind::Cone)
                    | Primitive(PrimitiveKind::Cube)
                    | Primitive(PrimitiveKind::SmoothTriangle)
                    | Primitive(PrimitiveKind::Triangle)
                    | Primitive(PrimitiveKind::Obj)
            ),
            MapState::In(Group) => matches!(child, Objects),
            MapState::In(Object) => false,       // attributes only
            MapState::In(Primitive(_)) => false, // attributes only
        }
    }
}

impl StateMachine for MapStateMachine {
    type State = MapState;
    type Input = MapEvent;
    type Output = MapOutput;
    type Error = MapStateError;

    fn current_state(&self) -> &Self::State {
        &self.state
    }

    fn transition(&mut self, input: &Self::Input) -> Result<(), Self::Error> {
        match input {
            MapEvent::BlockStart(kind) => {
                if Self::can_enter(&self.state, kind) {
                    self.push(MapState::In(kind.clone()));
                    Ok(())
                } else {
                    match self.state {
                        MapState::Root => Err(MapStateError::UnexpectedBlockAtRoot {
                            found: kind.clone(),
                        }),
                        _ => Err(MapStateError::UnexpectedChild {
                            parent: self.state.clone(),
                            child: kind.clone(),
                        }),
                    }
                }
            }
            MapEvent::BlockEnd => self.pop(),
        }
    }

    fn process(&mut self, input: &Self::Input) -> Result<Option<Self::Output>, Self::Error> {
        match input {
            MapEvent::BlockStart(kind) => {
                self.transition(input)?;
                Ok(Some(MapOutput::Entered(kind.clone())))
            }
            MapEvent::BlockEnd => {
                self.transition(input)?;
                Ok(Some(MapOutput::Exited(match &self.state {
                    MapState::In(k) => Some(k.clone()),
                    MapState::Root => None,
                })))
            }
        }
    }

    fn is_final_state(&self) -> bool {
        matches!(self.state, MapState::Root) && self.stack.is_empty()
    }

    fn reset(&mut self) {
        self.state = MapState::Root;
        self.stack.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_allows_only_top_blocks() {
        let mut sm = MapStateMachine::new();
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Camera))
            .is_ok());
        // close camera
        assert!(sm.transition(&MapEvent::BlockEnd).is_ok());

        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Lights))
            .is_ok());
        assert!(sm.transition(&MapEvent::BlockEnd).is_ok());

        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Materials))
            .is_ok());
        assert!(sm.transition(&MapEvent::BlockEnd).is_ok());

        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Objects))
            .is_ok());
        assert!(sm.transition(&MapEvent::BlockEnd).is_ok());

        // Not allowed: starting a Light at root
        let err = sm
            .transition(&MapEvent::BlockStart(BlockKind::Light))
            .unwrap_err();
        assert!(matches!(err, MapStateError::UnexpectedBlockAtRoot { .. }));
    }

    #[test]
    fn lights_contain_light_blocks_only() {
        let mut sm = MapStateMachine::new();
        sm.transition(&MapEvent::BlockStart(BlockKind::Lights))
            .unwrap();

        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Light))
            .is_ok());
        sm.transition(&MapEvent::BlockEnd).unwrap();

        // Pattern inside lights is invalid
        let err = sm
            .transition(&MapEvent::BlockStart(BlockKind::Pattern))
            .unwrap_err();
        assert!(matches!(err, MapStateError::UnexpectedChild { .. }));

        sm.transition(&MapEvent::BlockEnd).unwrap(); // close lights
    }

    #[test]
    fn materials_contain_material_then_pattern() {
        let mut sm = MapStateMachine::new();
        sm.transition(&MapEvent::BlockStart(BlockKind::Materials))
            .unwrap();

        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Material))
            .is_ok());
        // pattern allowed inside a material
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Pattern))
            .is_ok());
        // inside pattern -> pattern kind allowed
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::PatternKind(
                PatternKind::Solid
            )))
            .is_ok());
        // pattern kind can contain nested pattern kinds (for composite)
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::PatternKind(
                PatternKind::Stripe
            )))
            .is_ok());
        sm.transition(&MapEvent::BlockEnd).unwrap(); // close nested pattern kind
        sm.transition(&MapEvent::BlockEnd).unwrap(); // close pattern kind
        sm.transition(&MapEvent::BlockEnd).unwrap(); // close pattern
        sm.transition(&MapEvent::BlockEnd).unwrap(); // close material
        sm.transition(&MapEvent::BlockEnd).unwrap(); // close materials
    }

    #[test]
    fn objects_allow_group_object_and_primitives() {
        let mut sm = MapStateMachine::new();
        sm.transition(&MapEvent::BlockStart(BlockKind::Objects))
            .unwrap();

        // object
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Object))
            .is_ok());
        sm.transition(&MapEvent::BlockEnd).unwrap();

        // group with nested objects
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Group))
            .is_ok());
        let err = sm
            .transition(&MapEvent::BlockStart(BlockKind::Primitive(
                PrimitiveKind::Sphere,
            )))
            .unwrap_err();
        assert!(matches!(err, MapStateError::UnexpectedChild { .. }));

        // group -> objects is allowed
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Objects))
            .is_ok());
        // nested objects -> primitive allowed
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Primitive(
                PrimitiveKind::Sphere
            )))
            .is_ok());
        sm.transition(&MapEvent::BlockEnd).unwrap(); // primitive
        sm.transition(&MapEvent::BlockEnd).unwrap(); // nested objects
        sm.transition(&MapEvent::BlockEnd).unwrap(); // group

        // primitives at top-level objects
        assert!(sm
            .transition(&MapEvent::BlockStart(BlockKind::Primitive(
                PrimitiveKind::Triangle
            )))
            .is_ok());
        sm.transition(&MapEvent::BlockEnd).unwrap();

        sm.transition(&MapEvent::BlockEnd).unwrap(); // close objects
    }

    #[test]
    fn unexpected_end_at_root_is_error() {
        let mut sm = MapStateMachine::new();
        let err = sm.transition(&MapEvent::BlockEnd).unwrap_err();
        assert!(matches!(err, MapStateError::UnexpectedEndAtRoot));
    }
}
