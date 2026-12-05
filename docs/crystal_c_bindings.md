# Crystal ↔ C function pointers and callbacks

Notes collected while writing `uniffi-bindgen-crystal` (Crystal 1.22.3, macOS
arm64). Everything here was verified against the installed Crystal source at
`/opt/homebrew/Cellar/crystal/1.22.3/share/crystal/src` and the upstream
reference docs.

The short version:

| Situation | Use |
| --- | --- |
| You pass a Crystal callback to C | Typed `Proc` (`fun f(cb : (Int32 -> Void))`) — must be capture-free |
| The callback needs captured state | `Box.box(state)` + a capture-free trampoline + C `user_data` |
| C hands you a function pointer to call later | Wrap it: `Lib::Cb.new(ptr, Pointer(Void).null)` |
| C hands you a function pointer that itself takes a function pointer, and you need to forward it | Declare the nested parameter as `Void*`, then rebuild with `Proc(...).new(ptr, Pointer(Void).null)` at the call site |

---

## 1. How Crystal represents the two things

`Proc` is **two words**: `{fn_ptr, closure_data}`. A C function pointer is
**one word**. Crystal deliberately conflates them for ergonomics.

- `src/proc.cr` (top-of-file docs): “A `Proc` represents a function pointer
  with an optional context (the closure data).”
- `src/proc.cr:104`: `Proc.new(pointer : Void*, closure_data : Void*)`.
- `src/proc.cr:174-183`: `#pointer`, `#closure_data`, `#closure?`.
- `src/proc.cr:46-90`: the canonical “Passing a Proc to a C function” section,
  including the `Box.box` + `user_data` recipe.
- Reference docs:
  <https://crystal-lang.org/reference/master/syntax_and_semantics/c_bindings/callbacks.html>
  and <https://crystal-lang.org/reference/master/syntax_and_semantics/literals/proc.html>.

The compiler expands/contracts `Proc` values at *direct* C interchanges:

- lib calls: `src/compiler/crystal/codegen/call.cr:211` →
  `check_proc_is_not_closure`
- struct field assignment: `src/compiler/crystal/codegen/primitives.cr:940`
- return to C: `src/compiler/crystal/codegen/codegen.cr:903`
- semantic checks: `src/compiler/crystal/semantic/cleanup_transformer.cr:591`
  (“can't send closure to C function”) and `:593` (“can't set closure as C
  struct/union member”)

A proc literal becomes a closure when it captures a local/ivar or implicitly
calls `self` (`spawn`, `puts`, …):

- `src/compiler/crystal/semantic/main_visitor.cr:3392` `mark_as_closured`
- `src/compiler/crystal/semantic/main_visitor.cr:3414` `check_self_closured`
- `src/compiler/crystal/semantic/call.cr:305` / `:723` (implicit self calls)
- `src/compiler/crystal/codegen/codegen.cr:776` `visit(ProcLiteral)` →
  `is_closure = node.def.closure?`; for non-closures the closure context is
  null and only the function pointer is meaningful.
- `src/compiler/crystal/codegen/fun.cr:308-309`: the hidden closure argument is
  inserted **only** for closures.

> Red herring to avoid: in a mangled proc symbol like
> `~procProc(UInt64, Channel(Int32))@file.cr:12`, the trailing type is the
> proc’s **return type**, not a captured environment.

---

## 2. Passing a Crystal callback to C

Typed `Proc` is safe and checked, as long as the literal is capture-free:

```crystal
lib LibTicker
  fun on_tick(cb : (Int32 -> Void))
end

LibTicker.on_tick ->(tick : Int32) { puts tick }   # OK
```

Capturing a local is rejected at compile time (or raises at runtime if the
compiler cannot prove it):

```crystal
base = 10
LibTicker.on_tick ->(tick : Int32) { puts tick + base }
# Error: can't send closure to C function (closured vars: base)
```

### When you need captured state: `Box.box` + `user_data`

```crystal
# C: void set_tick(void (*cb)(int, void*), void *data);

lib LibTicker
  fun set_tick(cb : (Int32, Void* -> Void), data : Void*)
end

module Ticker
  # Root the box in Crystal too: C keeps the pointer after this call and the
  # GC has no way to know that.
  @@box : Void* = Pointer(Void).null

  def self.on_tick(&block : Int32 -> Nil)
    boxed = Box.box(block)
    @@box = boxed
    LibTicker.set_tick(->(tick : Int32, data : Void*) {
      Box(Proc(Int32, Nil)).unbox(data).call(tick)
    }, boxed)
  end
end
```

The trampoline itself must stay capture-free; only the *boxed* value carries
state. This is the pattern documented in `src/proc.cr:46-90`, used in
`src/xml/error.cr:38,87`, `src/xml/reader.cr:36`, and
`src/openssl/ssl/context.cr:177,238`.

If the C function can invoke a callback that raises, annotate the lib `fun`
with `@[Raises]` (see the reference page above), otherwise the exception can
abort the process.

---

## 3. Function pointers that C hands to you

Wrap them back into a typed `Proc` with a null closure context:

```crystal
lib LibFoo
  alias FreeFn = (Void* -> Void)
  fun get_free : FreeFn
end

free = LibFoo.get_free
callback = LibFoo::FreeFn.new(free.pointer, Pointer(Void).null)
callback.call(ptr)
```

This is exactly what the stdlib does:

- `src/xml.cr:201`:
  `xmlFree = LibXML::FreeFunc.new(xmlFree.pointer, Pointer(Void).null)`
- `src/crystal/system/win32/iocp.cr:25-31`: same for
  `Nt*WaitCompletionPacketProc`.

At this level everything is still type-checked; `Proc#closure_data` is null
because the pointer came from C.

---

## 4. The hard case: a C fn pointer that takes another fn pointer

This is the shape used by `uniffi` foreign futures (and by COM-style vtables):

```c
typedef void (*Func)(int);
typedef void (*Callback)(Func, int, int);

typedef struct { Callback cb; } Foo;

void twice(Func func, int x, int y) {
  func(x);
  func(y);
}

static const Foo foo_impl = { &twice };
const Foo *get_foo(void) { return &foo_impl; }
```

HertzDevil reproduced the plain failure in
<https://forum.crystal-lang.org/t/proc-vs-function-pointer/9121/11>:

```crystal
@[Link(ldflags: "#{__DIR__}/ext.o")]
lib Lib
  alias Func = Int32, Int32, Int32, Int32 ->
  alias Callback = Func, Int32, Int32, Int32, Int32 ->

  struct Foo
    cb : Callback
  end

  fun get_foo : Foo*
end

Lib.get_foo.value.cb.call(
  ->(x : Int32, y : Int32, z : Int32, w : Int32) : Nil { puts [x, y, z, w].join },
  1, 2, 3, 4
)
# prints: 0 1 2 3   (arguments shifted by one word)
```

A closure passed there is silently accepted too, and the last argument becomes
garbage (`1 2 3 -1080507584`). Root cause: Crystal thinks the callback
parameter is a two-word `Proc`, while the C ABI slot is one word.

### Manifestation we hit while generating bindings

Forwarding the received function pointer to a regular Crystal method (instead
of invoking it inline) turns the same mismatch into an LLVM verification
failure:

```
Module validation failed: Call parameter type does not match function signature!
  ptr %uniffi_future_callback
 %"->" = type { ptr, ptr }
 call void @"...dispatch_1<...>"(..., ptr %uniffi_future_callback, ...)
```

The parameter is one word inside the C callback but two words as a Crystal
method parameter, with no rebinding inserted. (crystal-lang/crystal#9249 has
the same message for an unrelated nilable-narrowing bug.)

### Workaround: `Void*` for the nested parameter

Forum-endorsed (thread 9121, post 11) and used by our generator:

```crystal
lib Lib
  alias Callback = Void*, Int32, Int32, Int32, Int32 ->
  # ...
end

def call_with(func : Lib::Callback, x : Int32)
  # rebuild only at the call site
  inner = Proc(Int32, Nil).new(func_pointer, Pointer(Void).null)
end
```

In a struct:

```crystal
lib Lib
  alias Func = (Int32 -> Void)

  alias Callback = (Void*, Int32 -> Void)   # Func position is opaque

  struct Foo
    cb : Callback
  end

  fun get_foo : Foo*
end

Lib.get_foo.value.cb.call(
  ->(inner_ptr : Void*, value : Int32) {
    inner = Lib::Func.new(inner_ptr, Pointer(Void).null)
    inner.call(value)
  },
  1
)
```

Tradeoff: that one parameter loses compile-time signature checking
(asterite’s objection in
<https://forum.crystal-lang.org/t/passing-crystal-callbacks-to-c-structs-with-safe-user-interfaces/499>).
Keep the `Void*` scoped: never let it escape, and rebuild a typed `Proc`
immediately for the actual call.

A dedicated `CProc` type would remove the tradeoff; that is the recurring
proposal in thread 9121 (posts 1, 2, 4, 9, 10, 11). Related open issue:
crystal-lang/crystal#214 (variadic C function pointers).

---

## 5. Threading and lifetime notes

- A C callback can run on any thread created by the C/Rust side. Crystal
  fibers, `Channel`, `spawn`, and blocking Crystal IO are thread-local
  machinery: do not touch them from an arbitrary foreign thread. Use atomics or
  a raw `write(2)` to a pipe, and let a Crystal fiber do the rest (see
  `UniFFI::AsyncRuntime` in `runtime/uniffi_runtime.cr`).
- In our uniffi bindings the vtable proc runs synchronously on the thread that
  calls `rust_future_poll`, which is the Crystal thread driving the future, so
  spawning from there is safe. The dropped-callback can still arrive later from
  another thread, hence the registry uses a mutex and no Crystal IO.
- Any object reachable only from C must be rooted in Crystal (`@@box`, registry,
  or an ivar); otherwise the GC may collect it while C still holds the pointer.
- Cancellation: keep the completion state in a registry and have the “dropped”
  callback unroot it. Completion must tolerate the state already being gone
  (Rust dropped the future first).

---

## 6. How `uniffi-bindgen-crystal` applies this

Async foreign calls (Rust awaiting a Crystal implementation) use exactly this
contract. Rust passes `uniffi_future_callback` (a function pointer),
`uniffi_callback_data`, and a `*mut ForeignFutureDroppedCallbackStruct`; the
foreign side completes later with a `ForeignFutureResult<T>`.

Generator pieces:

- `bindgen/src/pipeline/ffi.rs` — lowers `FfiType::Function` names starting
  with `ForeignFutureComplete` to `Void*`, so the completer is a plain pointer
  in the vtable struct and aliases.
- `bindgen/src/gen_crystal/callbacks.rs` — the vtable proc forwards that
  `Void*` to a normal method, which registers state and spawns a fiber; the
  fiber rebuilds the callback with `Proc(...).new(ptr, Pointer(Void).null)`.
- `runtime/uniffi_runtime.cr` — `UniFFI::ForeignFutures` roots
  `{completer, callback_data}` per handle; `cancel` unroots on a Rust drop;
  `take` returns the state once, so a cancelled future’s result is discarded.
  `FOREIGN_FUTURE_DROPPED_CALLBACK` is a capture-free proc that only calls
  `cancel`.

Generated shape (abridged):

```crystal
module AsyncAnswererVtable
  extend self
  HANDLES = UniFFI::HandleMap(AsyncAnswerer).new
  VTABLE : Pointer(LibAsyncCallbacks::VTableCallbackInterface...).malloc(1)

  def register : Nil
    # Write through the pointer: `VTABLE.value` would copy the struct and the
    # assignments would be lost.
    vtable = VTABLE
    vtable.value.uniffi_free  = ->(h : UInt64) { HANDLES.free(h); nil }
    vtable.value.uniffi_clone = ->(h : UInt64) { HANDLES.clone(h) }
    vtable.value.answer = ->(h : UInt64, v : UInt32, completer : Void*,
                             data : UInt64,
                             out_ptr : Pointer(LibAsyncCallbacks::ForeignFutureDroppedCallbackStruct)) {
      AsyncAnswererVtable.dispatch_answer(h, v, completer, data, out_ptr)
    }
    LibAsyncCallbacks.uniffi_uniffi_async_callbacks_fn_init_callback_vtable_asyncanswerer(VTABLE)
    nil
  end

  def dispatch_answer(h, v, completer, data, out_ptr) : Nil
    object = HANDLES.get(h)
    future = UniFFI::ForeignFutures.instance.register(completer, data)
    out_ptr.value.handle = future
    out_ptr.value.free = UniFFI::FOREIGN_FUTURE_DROPPED_CALLBACK

    spawn do
      result = uninitialized LibAsyncCallbacks::ForeignFutureResultRustBuffer
      result.call_status.code = UniFFI::CALL_SUCCESS
      result.call_status.error_buf = UniFFI::RustBuffer.new
      begin
        result.return_value = FfiConverterString.lower(object.answer(v))
      rescue ex
        result.call_status.code = UniFFI::CALL_UNEXPECTED_ERROR
        result.call_status.error_buf =
          Ffi.rustbuffer_from_bytes((ex.message || ex.class.name).to_slice)
      end

      if state = UniFFI::ForeignFutures.instance.take(future)
        callback = Proc(UInt64, LibAsyncCallbacks::ForeignFutureResultRustBuffer, Nil)
                     .new(state.completer, Pointer(Void).null)
        callback.call(state.callback_data, result)
      end
    end
  end
end
```

See `plans/inventory/codegen.md` for the generator-specific version of these
notes.

---

## 7. Small syntax gotchas

- `out` is a reserved word in Crystal; an FFI out-parameter must be named
  something like `out_ptr` (this bit us in generated vtable signatures).
- Structs referenced from `lib` declarations must be `@[Extern]` structs (or
  declared inside the `lib` block).
- `Pointer(T)` and `T*` are interchangeable in most `lib` positions; generated
  code uses `Pointer(T)` for clarity.
- A callback alias cannot be used as a proc-literal parameter annotation in
  every position (`Lib::Func` vs `Proc(...)` type identity); let the `lib`
  signature infer types where possible, or pass `Void*`.
- `@[Link("name")]` on each generated `lib` is harmless when several generated
  files link the same dylib; the linker may print a duplicate-library warning.

---

## 8. Error reference

| Message | Meaning |
| --- | --- |
| `can't send closure to C function` | Proc literal captures state; use `Box.box` + `user_data` |
| `can't set closure as C struct member` | Same, at struct-field assignment |
| `passing a closure to C is not allowed` | Runtime version of the above |
| `Module validation failed: Call parameter type does not match function signature!` | Forwarding a one-word C fn ptr as a two-word `Proc`; same ICE family as crystal-lang/crystal#9249 but this trigger is the `Proc` duality |
| `expected argument #1 ... to be Proc(...), not Proc(...)` | Type identity problems between lib aliases and `Proc` types when annotating literals; prefer letting the lib signature infer types, or use `Void*` |

---

## 9. Checklist for hand-written bindings and generators

1. Prefer typed `Proc` in `lib` signatures; let the compiler check closures.
2. If the callback needs state, add/find a `user_data` parameter and use
   `Box.box`; root the box for as long as C can call back.
3. Never store a closure in a C struct field; the compiler rejects it.
4. When C gives you a function pointer, wrap it with
   `Alias.new(ptr, Pointer(Void).null)` before calling.
5. When a C function pointer takes another function pointer, declare the nested
   parameter as `Void*` (in the alias/struct and in any Crystal method it is
   forwarded to) and rebuild a typed `Proc` at the call site.
6. Assume callbacks may run on foreign threads: no fibers/channels/IO; use
   atomics or a pipe.
7. Root any state shared with C; unroot on the completion/cancellation edge.
8. If a C function runs a callback that can raise, annotate it `@[Raises]`.

---

## 10. Links

### Crystal docs

- C binding callbacks: <https://crystal-lang.org/reference/master/syntax_and_semantics/c_bindings/callbacks.html>
- Proc literals: <https://crystal-lang.org/reference/master/syntax_and_semantics/literals/proc.html>
- `Proc` API: <https://crystal-lang.org/api/master/Proc.html>
- `Box` API: <https://crystal-lang.org/api/master/Box.html>

### Crystal source (installed 1.22.3)

- `src/proc.cr:46-104` — C-callback docs, `Proc.new(pointer, closure_data)`
- `src/proc.cr:174-183` — `pointer`, `closure_data`, `closure?`
- `src/xml.cr:201` — re-wrapping a C function pointer
- `src/crystal/system/win32/iocp.cr:25-31` — same pattern
- `src/xml/error.cr`, `src/openssl/ssl/context.cr` — `Box.box` trampolines
- `src/compiler/crystal/codegen/codegen.cr:776` — `visit(ProcLiteral)`
- `src/compiler/crystal/codegen/fun.cr:308-309` — hidden closure arg only for
  closures
- `src/compiler/crystal/semantic/main_visitor.cr:3392,3414` — closure analysis
- `src/compiler/crystal/semantic/cleanup_transformer.cr:591-593` — closure
  rejection messages
- `src/compiler/crystal/codegen/primitives.cr:940` — struct field assignment
  check

### Forum

- [`Proc` vs. function pointer](https://forum.crystal-lang.org/t/proc-vs-function-pointer/9121)
  — posts 1, 2, 3, 4 (root cause); **post 11** (C fn ptr taking a fn ptr,
  argument shift, `Void*` workaround)
- [Passing Crystal callbacks to C structs with safe user interfaces](https://forum.crystal-lang.org/t/passing-crystal-callbacks-to-c-structs-with-safe-user-interfaces/499)
  — `Box.box` tutorial; asterite’s argument against `Void*`
- [Lib Struct Function Pointers for C Function](https://forum.crystal-lang.org/t/lib-struct-function-pointers-for-c-function/5557)
  — alias-per-field pattern, stdlib `lib_z.cr` reference
- [Is there a way to know at compile time if a Proc is a closure?](https://forum.crystal-lang.org/t/is-there-a-way-to-know-at-compile-time-if-a-proc-is-a-closure/6950)
- [C bindings with callback](https://forum.crystal-lang.org/t/c-bindings-with-callback/6729)
- [Help: c binding of function that takes callback](https://forum.crystal-lang.org/t/help-c-binding-of-function-that-takes-callback/325)

### GitHub issues (reference only)

- crystal-lang/crystal#9249 — `Module validation failed: Call parameter type
  does not match function signature!` (same message, different trigger)
- crystal-lang/crystal#5364 — compiler ICE with C bindings
- crystal-lang/crystal#13209 — closed codegen bug with the same message
- crystal-lang/crystal#214 — C function pointers with varargs
- crystal-lang/crystal#2029 — historical discussion of binding closures to C
