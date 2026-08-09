# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Saba is a web browser implementation written in Rust that runs on WasabiOS (a custom toy operating system). This is an educational project demonstrating browser engine fundamentals in a no-std, bare metal environment.

## Development Commands

### Building and Running
- `make build` - Cross-compiles for x86_64-unknown-none bare metal target
- `make run` - Delegates to parent WasabiOS make run
- `./run_on_wasabi.sh` - Sets up WasabiOS environment and runs the browser
- `make test` - Runs unit tests
- `make clippy` - Lints code for both target and host platforms

### Debugging Commands
- `make objdump` - Disassemble the binary
- `make nm` - List symbols
- `make readelf` - Examine ELF headers
- `make hexdump` - Raw binary dump

## Architecture

### Core Browser Pipeline
The browser follows a traditional rendering pipeline:
```
HTTP Response → HTML Parser → DOM Tree → CSS Parser → CSSOM → Layout Tree → Display Items → WasabiUI Rendering
```

### Key Components

**Browser (`saba_core/src/browser.rs`)**
- Top-level browser instance managing pages
- Currently single-page focused
- Entry point for the rendering pipeline

**Page (`saba_core/src/renderer/page.rs`)**
- Central orchestrator coordinating the entire rendering process
- Manages the flow from HTML response to display items
- Key method: `receive_response()` handles complete rendering pipeline

**HTML Processing (`saba_core/src/renderer/html/`)**
- Tokenizer converts HTML text into tokens
- Parser implements HTML5 parsing algorithm with state machine
- Creates DOM tree with proper parent-child relationships

**CSS Processing (`saba_core/src/renderer/css/`)**
- CSS tokenizer and parser create CSSOM from stylesheets
- Handles style application and computed style calculations

**Layout Engine (`saba_core/src/renderer/layout/`)**
- LayoutView manages layout tree construction
- LayoutObject represents nodes with computed styles and positioning
- Calculates final sizes and positions for rendering

**Display System (`saba_core/src/display_item.rs`)**
- DisplayItem enum (Rect, Text) represents renderable primitives
- WasabiUI handles actual screen rendering

### Workspace Structure
- `saba_core/` - Core browser engine (no-std)
- `net/wasabi/` - Network layer for WasabiOS HTTP requests
- `ui/wasabi/` - UI integration with WasabiOS graphics
- `src/main.rs` - Application entry point tying components together

## Special Environment Considerations

**No-std Environment**
- Entire codebase uses `#![no_std]` and `#![no_main]`
- Uses `alloc` crate for heap allocations
- Memory management through WasabiOS abstractions

**WasabiOS Integration**
- Requires WasabiOS as runtime platform
- Uses `noli` crate for OS system calls
- Custom target: x86_64-unknown-none for bare metal execution

**Rust Toolchain**
- Pinned to nightly-2024-01-01 in rust-toolchain.toml
- Cross-compilation setup required for bare metal target

## Memory Management Patterns

The codebase extensively uses `Rc<RefCell<>>` for shared ownership due to no-std constraints:
- Browser contains `Rc<RefCell<Page>>`
- DOM nodes use `Rc<RefCell<Node>>` for tree structures
- Layout objects use similar patterns for tree relationships

## Error Handling

Custom Error enum in `saba_core/src/error.rs` covers:
- Network errors (HTTP failures)
- Parsing errors (HTML/CSS malformed content)
- UI errors (rendering failures)

## Testing

Limited test coverage currently exists:
- Unit tests primarily in `saba_core/src/http.rs` for HTTP parsing
- Run with `cargo test` or `make test`
- No integration tests for rendering pipeline yet

## Development Workflow

1. Make changes to core engine in `saba_core/`
2. Build with `make build` to catch cross-compilation issues
3. Test with `./run_on_wasabi.sh` to run on WasabiOS
4. Use debugging commands to inspect bare metal binary if needed

The project serves as an educational implementation showing how browser engines work at a fundamental level, without the complexity of full operating system environments.