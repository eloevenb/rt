use std::fmt::Debug;

/// Core trait for tokenizing input text into tokens
pub trait Tokenizer<T> {
    type Error: Debug;

    /// Tokenize the input text into a vector of tokens
    fn tokenize(&self, input: &str) -> Result<Vec<T>, Self::Error>;

    /// Peek at the next token without consuming it
    fn peek<'a>(&self, tokens: &'a [T], position: usize) -> Option<&'a T>;

    /// Check if we're at the end of tokens
    fn is_at_end(&self, tokens: &[T], position: usize) -> bool {
        position >= tokens.len()
    }
}

/// State machine trait for parsing with state management
pub trait StateMachine {
    type State: Clone + Debug;
    type Input;
    type Output;
    type Error: Debug;

    /// Get the current state
    fn current_state(&self) -> &Self::State;

    /// Transition to a new state based on input
    fn transition(&mut self, input: &Self::Input) -> Result<(), Self::Error>;

    /// Process input in the current state
    fn process(&mut self, input: &Self::Input) -> Result<Option<Self::Output>, Self::Error>;

    /// Check if we're in a final/accepting state
    fn is_final_state(&self) -> bool;

    /// Reset the state machine to initial state
    fn reset(&mut self);
}

/// Generic parser trait that can parse different file formats
pub trait Parser<Input, Output> {
    type Error: Debug;

    /// Parse from a file path
    fn parse_file(&self, file_path: &str) -> Result<Output, Self::Error>;

    /// Parse from string content
    fn parse_content(&self, content: &str) -> Result<Output, Self::Error>;

    /// Validate the parsed output
    fn validate(&self, _output: &Output) -> Result<(), Self::Error> {
        // Default implementation does nothing
        Ok(())
    }
}

/// Trait for parsers that can handle different sections/blocks
pub trait BlockParser<T> {
    type Block;
    type Error: Debug;

    /// Parse a specific block starting at the given token index
    fn parse_block(
        &self,
        tokens: &[T],
        start_index: usize,
    ) -> Result<(Self::Block, usize), Self::Error>;

    /// Identify what type of block this is
    fn identify_block(&self, tokens: &[T], index: usize) -> Option<String>;
}

/// Trait for converting between different representations
pub trait Convert<From, To> {
    type Error: Debug;

    /// Convert from one type to another
    fn convert(&self, from: From) -> Result<To, Self::Error>;
}

/// Trait for parsers that maintain context/state during parsing
pub trait ContextualParser<Context, Input, Output> {
    type Error: Debug;

    /// Parse with a given context
    fn parse_with_context(
        &self,
        input: Input,
        context: &mut Context,
    ) -> Result<Output, Self::Error>;

    /// Create a default context
    fn default_context(&self) -> Context;
}
