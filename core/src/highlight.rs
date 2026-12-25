//! Colors for code. One small scanner with a table of languages, instead of
//! a grammar per language: it finds comments, strings, numbers, keywords, types
//! and calls. It never fails; what it does not know stays plain.
//!
//! Classes: c comment, s string, n number, k keyword, t type, f function,
//! v variable, a annotation, p property, i inserted, d deleted.

use crate::escape;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Code,
    /// `key: value` or `key = value` lines.
    Data,
    Markup,
    Style,
    Diff,
    Tex,
}

struct Language {
    names: &'static str,
    kind: Kind,
    /// Starts of comments that run to the end of the line.
    line: &'static [&'static str],
    block: &'static [(&'static str, &'static str)],
    /// Quotes, and whether a string may contain line breaks.
    strings: &'static [(&'static str, bool)],
    keywords: &'static str,
    ignore_case: bool,
    /// `$name` is a variable.
    dollar: bool,
}

const fn code(names: &'static str, keywords: &'static str) -> Language {
    Language { names, kind: Kind::Code, line: &["//"], block: C, strings: PLAIN, keywords, ignore_case: false, dollar: false }
}

type Blocks = &'static [(&'static str, &'static str)];
type Quotes = &'static [(&'static str, bool)];
const C: Blocks = &[("/*", "*/")];
const PLAIN: Quotes = &[("\"", false), ("'", false)];
const TRIPLE: Quotes = &[("\"\"\"", true), ("'''", true), ("\"", false), ("'", false)];
const BACKTICK: Quotes = &[("\"", false), ("'", false), ("`", true)];
const SHELL: Quotes = &[("\"", true), ("'", true)];
const HASH: &[&str] = &["#"];

const LANGUAGES: &[Language] = &[
    code("rust rs", "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self static struct super trait true type union unsafe use where while"),
    code("c h", "auto break case char const continue default do double else enum extern float for goto if inline int long register restrict return short signed sizeof static struct switch typedef union unsigned void volatile while bool true false NULL nullptr #include #define #ifdef #ifndef #if #else #elif #endif #pragma #undef #error"),
    code("cpp c++ cc cxx hpp hxx cuda arduino ino glsl hlsl metal", "alignas alignof auto bool break case catch char class co_await co_return co_yield concept const consteval constexpr constinit continue decltype default delete do double else enum explicit export extern false final float for friend goto if inline int long mutable namespace new noexcept nullptr operator override private protected public register requires return short signed sizeof static static_assert static_cast dynamic_cast reinterpret_cast const_cast struct switch template this thread_local throw true try typedef typeid typename union unsigned using virtual void volatile while uniform varying in out #include #define #ifdef #ifndef #if #else #elif #endif #pragma #undef #error"),
    code("objc objective-c objectivec mm objcpp objective-c++", "auto break case char const continue default do double else enum extern float for goto if inline int long return short signed sizeof static struct switch typedef union unsigned void volatile while self super nil YES NO BOOL id instancetype in @interface @implementation @end @property @protocol @class @selector @synthesize @dynamic @import @autoreleasepool @try @catch @finally @throw @optional @required #import #include #define #ifdef #ifndef #if #else #elif #endif #pragma"),
    code("csharp cs c#", "abstract as async await base bool break byte case catch char checked class const continue decimal default delegate do double else enum event explicit extern false finally fixed float for foreach get if implicit in int interface internal is lock long namespace new null object operator out override params private protected public readonly record ref return sbyte sealed set short sizeof static string struct switch this throw true try typeof uint ulong unchecked unsafe ushort using var virtual void volatile when where while yield"),
    Language { strings: TRIPLE, ..code("java groovy gradle", "abstract assert boolean break byte case catch char class const continue def default do double else enum extends final finally float for if implements import in instanceof int interface long native new null package permits private protected public record return sealed short static strictfp super switch synchronized this throw throws transient true false try var void volatile while yield") },
    Language { strings: TRIPLE, ..code("kotlin kt kts", "abstract actual annotation as break by catch class companion const constructor continue crossinline data do else enum expect external false final finally for fun get if import in infix init inline inner interface internal is lateinit noinline null object open operator out override package private protected public reified return sealed set super suspend tailrec this throw true try typealias val var vararg when where while") },
    Language { strings: TRIPLE, ..code("swift", "actor any as associatedtype async await break case catch class continue convenience default defer deinit do else enum extension fallthrough false fileprivate final for func get guard if import in indirect infix init inout internal is isolated lazy let mutating nil nonisolated open operator override postfix precedencegroup prefix private protocol public repeat required rethrows return self Self set some static struct subscript super switch throw throws true try typealias unowned var weak where while") },
    Language { strings: BACKTICK, ..code("go golang", "break case chan const continue default defer else fallthrough false for func go goto if import interface iota map nil package range return select struct switch true type var any bool byte error float32 float64 int int8 int16 int32 int64 rune string uint uint8 uint16 uint32 uint64 uintptr") },
    Language { strings: BACKTICK, ..code("javascript js jsx mjs cjs typescript ts tsx mts cts json5 jsonc vue svelte", "abstract any as asserts async await boolean break case catch class const constructor continue debugger declare default delete do else enum export extends false finally for from function get if implements import in infer instanceof interface is keyof let namespace never new null number object of override private protected public readonly return satisfies set static string super switch symbol this throw true try type typeof undefined unique unknown var void while with yield") },
    Language { strings: TRIPLE, line: HASH, block: &[], ..code("python py py3 python3 ipython pyi starlark bazel", "False None True and as assert async await break case class continue def del elif else except finally for from global if import in is lambda match nonlocal not or pass raise return self try while with yield") },
    Language { line: HASH, block: &[("=begin", "=end")], ..code("ruby rb", "BEGIN END alias and begin break case class def defined? do else elsif end ensure extend false for if in include module next nil not or private protected public raise redo require require_relative rescue retry return self super then true undef unless until when while yield attr_accessor attr_reader attr_writer") },
    Language { line: &["//", "#"], dollar: true, ..code("php", "abstract and array as break callable case catch class clone const continue declare default do echo else elseif empty enum extends false final finally fn for foreach function global goto if implements include include_once instanceof insteadof interface isset list match namespace new null or print private protected public readonly require require_once return static string int float bool switch throw trait true try unset use var void while xor yield") },
    Language { line: HASH, block: &[("=pod", "=cut")], dollar: true, ..code("perl pl pm", "and cmp continue do else elsif eq for foreach ge gt if last le local lt my ne next no not or our package print redo require return sub undef unless until use while xor") },
    Language { line: &["--"], block: &[("--[[", "]]")], strings: &[("[[", true), ("\"", false), ("'", false)], ..code("lua luau", "and break do else elseif end false for function goto if in local nil not or repeat return then true until while") },
    Language { line: HASH, block: &[], ..code("r", "break else FALSE for function if in Inf NA NaN next NULL repeat return TRUE while library") },
    Language { line: HASH, block: &[("#=", "=#")], strings: &[("\"\"\"", true), ("\"", false)], ..code("julia jl", "abstract baremodule begin break catch const continue do else elseif end export false finally for function global if import in isa let local macro module mutable nothing primitive quote return struct true try type using where while") },
    Language { line: HASH, block: &[], strings: SHELL, dollar: true, ..code("bash sh shell zsh fish ksh console terminal shell-session", "alias break case cd continue do done echo elif else end esac eval exec exit export fi for function if in local printf read readonly return select set shift source sudo test then trap unset until while begin and or not") },
    Language { line: HASH, block: &[("<#", "#>")], strings: SHELL, dollar: true, ignore_case: true, ..code("powershell ps1 pwsh ps", "begin break catch class continue data do dynamicparam else elseif end enum exit filter finally for foreach from function if in param process return switch throw trap try until using while") },
    Language { line: &["::", "rem ", "REM "], block: &[], ignore_case: true, ..code("batch bat cmd", "call cd copy del do echo else endlocal exist exit for goto if in md mkdir move not off on pause rd ren rmdir set setlocal shift start type") },
    Language { line: &["--"], ignore_case: true, strings: &[("'", true), ("\"", false), ("`", false)], ..code("sql mysql postgresql postgres pgsql sqlite plsql tsql", "add all alter and any as asc auto_increment begin between bigint boolean by case cast char check column commit constraint create cross current_timestamp database date datetime decimal default delete desc distinct drop else end exists explain false fetch float for foreign from full function grant group having if in index inner insert int integer intersect into is join json jsonb key left like limit not null numeric offset on or order outer over partition primary procedure real recursive references replace returning returns right rollback row rows select serial set smallint table temporary text then time timestamp to transaction trigger true truncate union unique update use using uuid values varchar view when where while window with") },
    Language { strings: TRIPLE, ..code("dart", "abstract as assert async await base bool break case catch class const continue covariant default deferred do double dynamic else enum export extends extension external factory false final finally for get hide if implements import in int interface is late library mixin new null on operator part required rethrow return sealed set show static String super switch sync this throw true try typedef var void when while with yield") },
    Language { strings: TRIPLE, ..code("scala sc", "abstract case catch class def do else enum export extends extension false final finally for given if implicit import inline lazy match new null object override package private protected return sealed super then this throw trait transparent true try type using val var while with yield") },
    Language { line: &["--"], block: &[("{-", "-}")], strings: &[("\"", false)], ..code("haskell hs elm purescript", "as case class data default deriving do else family forall foreign hiding if import in infix infixl infixr instance let module newtype of qualified then type where") },
    Language { line: &[], block: &[("(*", "*)")], strings: &[("\"", true)], ..code("ocaml ml fsharp fs f# sml", "and as assert begin class constraint do done downto else end exception external false for fun function functor if in include inherit initializer lazy let match member method module mutable new nonrec object of open or private rec sig struct then to true try type use val virtual when while with yield") },
    Language { line: HASH, block: &[], strings: TRIPLE, ..code("elixir ex exs", "after alias and case catch cond def defexception defguard defimpl defmacro defmodule defp defprotocol defstruct do else end false fn for if import in nil not or quote raise receive require rescue true try unless unquote use when with") },
    Language { line: &["%"], block: &[], ..code("erlang erl", "after and andalso band begin bnot bor bsl bsr bxor case catch cond div end fun if let not of or orelse receive rem try when xor") },
    Language { line: &[";"], block: &[("#|", "|#")], strings: &[("\"", true)], ..code("clojure clj cljs lisp scheme racket elisp emacs-lisp", "and begin case catch cond def define defmacro defn defun defvar do doseq fn for if import lambda let let* letfn letrec loop nil not ns or progn quote recur require set! setq throw true false try unless when") },
    code("zig", "align allowzero and anyframe anytype asm async await break callconv catch comptime const continue defer else enum errdefer error export extern false fn for if inline noalias null opaque or orelse packed pub resume return struct suspend switch test threadlocal true try undefined union unreachable usingnamespace var volatile while bool void type usize isize"),
    Language { line: &["%"], block: &[("%{", "%}")], ..code("matlab octave", "break case catch classdef continue else elseif end for function global if methods otherwise parfor persistent properties return switch try while true false") },
    Language { line: HASH, block: &[], ignore_case: true, dollar: true, ..code("dockerfile docker containerfile", "add arg as cmd copy entrypoint env expose from healthcheck label maintainer onbuild run shell stopsignal user volume workdir") },
    Language { line: HASH, block: &[], dollar: true, ..code("makefile make mk", "define else endef endif export ifdef ifeq ifndef ifneq include override unexport vpath .PHONY") },
    Language { line: HASH, block: &[("#[[", "]]")], ignore_case: true, dollar: true, strings: SHELL, ..code("cmake", "add_custom_command add_custom_target add_executable add_library add_subdirectory add_test cmake_minimum_required else elseif endforeach endfunction endif endmacro endwhile find_package find_program foreach function if include install list macro message option project return set set_property target_compile_definitions target_compile_features target_compile_options target_include_directories target_link_libraries while public private interface required version on off true false") },
    Language { line: HASH, ..code("hcl terraform tf nix", "assert data dynamic else false for for_each if import in inherit let locals module null output provider rec resource terraform then true variable with") },
    Language { strings: TRIPLE, line: HASH, block: &[], ..code("graphql gql", "directive enum extend false fragment implements input interface mutation null on query scalar schema subscription true type union Boolean Float ID Int String") },
    code("protobuf proto", "bool bytes double enum extend extensions false fixed32 fixed64 float import int32 int64 map message oneof option optional package public repeated required reserved returns rpc service sfixed32 sfixed64 sint32 sint64 stream string syntax to true uint32 uint64"),
    code("solidity sol", "abstract address as bool break bytes calldata case catch constant constructor continue contract delete do else emit enum error event external false fallback for function if immutable import indexed interface internal is library mapping memory modifier new override payable pragma private public pure receive return returns revert require storage string struct this true try type uint uint256 int256 unchecked using view virtual while"),
    Language { strings: &[("\"", false)], ..code("verilog systemverilog sv v", "always always_comb always_ff assign begin bit case default else end endcase endfunction endgenerate endmodule endtask enum for function generate genvar if initial inout input int integer localparam logic module negedge output packed parameter posedge real reg signed struct task typedef unsigned wire while") },
    Language { line: &["--"], block: C, strings: &[("\"", false)], ignore_case: true, ..code("vhdl ada", "all and architecture array begin body case component constant downto else elsif end entity for function generate generic if in inout is library loop map not of or others out package port procedure process range record rising_edge signal std_logic std_logic_vector subtype then to type until use variable wait when while with xor") },
    Language { line: &["!"], block: &[], ignore_case: true, ..code("fortran f90 f95", "allocatable allocate call character complex contains cycle deallocate dimension do else elseif end enddo endif exit function if implicit in inout integer intent interface kind logical module none out parameter print program public private real return select subroutine then type use while write") },
    Language { line: &[";", "#", "//"], ignore_case: true, ..code("asm nasm assembly armasm x86asm", "adc add and b bl call cmp db dd div dq dw equ extern global inc dec int ja jb je jmp jne jz jnz ldr lea leave loop mov movq mul neg nop not or pop push ret section segment shl shr str sub svc syscall test xor") },
    Language { line: &["\""], block: &[], strings: &[("'", false)], dollar: false, ..code("vim viml vimscript", "autocmd call command echo else elseif endfor endfunction endif endwhile execute for function if in let map nmap nnoremap noremap return set setlocal source syntax vmap while") },
    Language { line: HASH, block: &[], dollar: true, ..code("nginx", "events http if include listen location proxy_pass return rewrite root server server_name set ssl_certificate ssl_certificate_key upstream on off") },
    Language { line: &["//"], strings: TRIPLE, ..code("typst", "let set show import include if else for while return context none auto true false") },
    Language { kind: Kind::Data, line: &[], block: &[], ..code("json geojson webmanifest", "true false null") },
    Language { kind: Kind::Data, line: HASH, block: &[], ..code("yaml yml", "true false null yes no on off") },
    Language { kind: Kind::Data, line: HASH, block: &[], strings: TRIPLE, ..code("toml", "true false inf nan") },
    Language { kind: Kind::Data, line: &["#", ";"], block: &[], ignore_case: true, ..code("ini cfg conf config properties dotenv env editorconfig gitconfig systemd desktop", "true false yes no on off") },
    Language { kind: Kind::Markup, line: &[], block: &[("<!--", "-->")], ..code("html xml svg xhtml plist xsl xsd rss atom htm", "") },
    Language { kind: Kind::Style, line: &[], ..code("css", "!important @media @import @font-face @keyframes @supports @layer @container @page") },
    Language { kind: Kind::Style, ..code("scss less sass", "!important !default @media @import @use @forward @mixin @include @function @return @if @else @each @for @while @extend @font-face @keyframes @supports @layer") },
    Language { kind: Kind::Diff, line: &[], block: &[], ..code("diff patch udiff", "") },
    Language { kind: Kind::Tex, line: &["%"], block: &[], ..code("latex tex bibtex", "") },
];

/// Code as HTML. Unknown languages are only escaped.
pub fn highlight(language: &str, code: &str) -> String {
    let name = language.to_ascii_lowercase();
    match LANGUAGES.iter().find(|l| l.names.split(' ').any(|n| n == name)) {
        Some(found) if found.kind == Kind::Diff => diff(code),
        Some(found) if found.kind == Kind::Markup => markup(code),
        Some(found) => Scanner::new(found, code).run(),
        None => escape(code),
    }
}

fn span(out: &mut String, class: &str, text: &str) {
    if class.is_empty() || text.trim().is_empty() {
        *out += &escape(text);
    } else {
        *out += &format!("<i class=\"{class}\">{}</i>", escape(text));
    }
}

fn diff(code: &str) -> String {
    let mut out = String::new();
    for line in code.split_inclusive('\n') {
        let class = match line.as_bytes().first() {
            _ if line.starts_with("+++") || line.starts_with("---") || line.starts_with("diff ") || line.starts_with("index ") => "c",
            Some(b'+') => "i",
            Some(b'-') => "d",
            Some(b'@') => "a",
            _ => "",
        };
        span(&mut out, class, line);
    }
    out
}

fn markup(code: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    while let Some(at) = rest.find(['<', '&']) {
        out += &escape(&rest[..at]);
        rest = &rest[at..];
        if rest.starts_with("<!--") {
            let end = rest.find("-->").map_or(rest.len(), |e| e + 3);
            span(&mut out, "c", &rest[..end]);
            rest = &rest[end..];
        } else if rest.starts_with('&') {
            let end = rest.char_indices().take(12).find(|(_, c)| *c == ';').map_or(1, |(i, _)| i + 1);
            span(&mut out, if end > 1 { "n" } else { "" }, &rest[..end]);
            rest = &rest[end..];
        } else {
            let name = rest.char_indices().skip(1).find(|(_, c)| !(c.is_alphanumeric() || "/!?-:_.".contains(*c))).map_or(rest.len(), |(i, _)| i);
            span(&mut out, if name > 1 { "k" } else { "" }, &rest[..name]);
            rest = &rest[name..];
            if name == 1 {
                continue;
            }
            // Attributes, up to the end of the tag.
            while let Some(c) = rest.chars().next() {
                let end = match c {
                    '>' => {
                        span(&mut out, "k", ">");
                        rest = &rest[1..];
                        break;
                    }
                    '<' => break,
                    '"' | '\'' => rest[1..].find(c).map_or(rest.len(), |e| e + 2),
                    _ if c.is_alphanumeric() => rest.find(|c: char| !(c.is_alphanumeric() || "-:_.@".contains(c))).unwrap_or(rest.len()),
                    _ => c.len_utf8(),
                };
                let class = if c == '"' || c == '\'' { "s" } else if c.is_alphanumeric() { "p" } else if c == '/' || c == '?' { "k" } else { "" };
                span(&mut out, class, &rest[..end]);
                rest = &rest[end..];
            }
        }
    }
    out + &escape(rest)
}

struct Scanner<'a> {
    language: &'static Language,
    keywords: std::collections::HashSet<&'static str>,
    rest: &'a str,
    out: String,
    /// Nothing but space so far in this line.
    line_start: bool,
    depth: usize,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl<'a> Scanner<'a> {
    fn new(language: &'static Language, code: &'a str) -> Self {
        Self { language, keywords: language.keywords.split(' ').collect(), rest: code, out: String::with_capacity(code.len() * 2), line_start: true, depth: 0 }
    }

    fn take(&mut self, class: &str, length: usize) {
        let (text, rest) = self.rest.split_at(length);
        span(&mut self.out, class, text);
        self.rest = rest;
        self.line_start = match text.rsplit_once('\n') {
            Some((_, last)) => last.trim().is_empty(),
            None => self.line_start && text.trim().is_empty(),
        };
    }

    fn line_length(&self) -> usize {
        self.rest.find('\n').unwrap_or(self.rest.len())
    }

    fn run(mut self) -> String {
        let mut before = ' ';
        while let Some(c) = self.rest.chars().next() {
            let length = self.rest.len();
            let from = self.rest;
            self.step(c, before);
            debug_assert!(self.rest.len() < length);
            before = from[..length - self.rest.len()].chars().next_back().unwrap_or(c);
        }
        self.out
    }

    fn step(&mut self, c: char, before: char) {
        let language = self.language;
        if c.is_whitespace() {
            let end = self.rest.find(|c: char| !c.is_whitespace()).unwrap_or(self.rest.len());
            return self.take("", end);
        }
        if let Some((open, close)) = language.block.iter().find(|(open, _)| self.rest.starts_with(open)) {
            let end = self.rest[open.len()..].find(close).map_or(self.rest.len(), |e| open.len() + e + close.len());
            return self.take("c", end);
        }
        // "#" and "%" also have other meanings in the middle of a word.
        let free = self.line_start || before.is_whitespace() || !matches!(c, '#' | '%' | ';' | '"' | ':');
        if free && language.line.iter().any(|start| self.rest.starts_with(start)) && !(before == ':' && c == '/') {
            return self.take("c", self.line_length());
        }
        if language.kind == Kind::Data && self.line_start && self.data_key(c) {
            return;
        }
        if language.kind == Kind::Tex {
            return self.tex(c);
        }
        // An escaped quote does not start a string.
        if c == '\\' && language.names.starts_with("bash") {
            let end = 1 + self.rest[1..].chars().next().map_or(0, char::len_utf8);
            return self.take("", end);
        }
        // An apostrophe in a word, or the transpose of a matrix.
        if c == '\'' && (language.kind == Kind::Data && is_word(before) || language.names.starts_with("matlab") && (is_word(before) || matches!(before, ')' | ']' | '}' | '.'))) {
            return self.take("", 1);
        }
        if let Some((quote, multi)) = language.strings.iter().find(|(quote, _)| self.rest.starts_with(quote)) {
            if let Some(end) = self.string_end(quote, *multi) {
                let key = language.kind == Kind::Data && self.rest[end..].trim_start_matches(' ').starts_with(':');
                return self.take(if key { "p" } else { "s" }, end);
            }
            return self.take("", c.len_utf8());
        }
        if c.is_ascii_digit() {
            // 1'000 in C and C++.
            let marks = ["c h", "cpp ", "objc "].iter().any(|names| language.names.starts_with(names));
            let digit_follows = |i: usize| self.rest[i + 1..].starts_with(|c: char| c.is_ascii_hexdigit());
            let end = self.rest.char_indices().find(|(i, c)| !(c.is_alphanumeric() || matches!(c, '.' | '_') || marks && *c == '\'' && digit_follows(*i))).map_or(self.rest.len(), |(i, _)| i);
            let end = self.rest[..end].trim_end_matches('.').len();
            return self.take("n", end);
        }
        if language.kind == Kind::Style {
            return self.style(c);
        }
        if c == '$' && language.dollar {
            let brace = if self.rest.starts_with("${") { self.rest.char_indices().take(200).take_while(|(_, c)| *c != '\n').find(|(_, c)| *c == '}').map(|(e, _)| e + 1) } else { None };
            let name = self.rest[1..].find(|c: char| !is_word(c)).map_or(self.rest.len(), |e| e + 1);
            let end = brace.unwrap_or(if name == 1 { (1 + self.rest[1..].chars().next().filter(|c| "?!@#*$".contains(*c)).map_or(0, char::len_utf8)).max(1) } else { name });
            return self.take(if end > 1 { "v" } else { "" }, end);
        }
        if is_word(c) || matches!(c, '@' | '#' | '.') {
            let end = self.rest.char_indices().skip(1).find(|(_, c)| !(is_word(*c) || (self.language.names.starts_with("clojure") && *c == '-'))).map_or(self.rest.len(), |(i, _)| i);
            return self.word(c, end, before);
        }
        self.take("", c.len_utf8());
    }

    fn word(&mut self, c: char, end: usize, before: char) {
        let (word, after) = self.rest.split_at(end);
        let lower;
        let known = if self.language.ignore_case {
            lower = word.to_ascii_lowercase();
            lower.as_str()
        } else {
            word
        };
        let class = if self.keywords.contains(known) && before != '.' {
            "k"
        } else if c == '@' && end > 1 {
            "a"
        } else if !is_word(c) {
            ""
        } else if after.starts_with('(') || after.starts_with("!(") || after.starts_with("![") {
            "f"
        } else if c.is_uppercase() && word.chars().any(char::is_lowercase) {
            "t"
        } else if c.is_uppercase() && end > 1 && !self.language.ignore_case {
            "n"
        } else {
            ""
        };
        self.take(class, end);
    }

    fn string_end(&self, quote: &str, multi: bool) -> Option<usize> {
        let first = quote.chars().next()?;
        let mut from = quote.len();
        // 'a is a lifetime in Rust, and an apostrophe elsewhere.
        if quote == "'" && self.language.names.starts_with("rust") {
            let inner = &self.rest[1..];
            let length = match inner.strip_prefix('\\') {
                Some(escaped) => escaped.find('\'').filter(|e| *e < 12).map(|e| e + 1),
                None => inner.chars().next().map(char::len_utf8),
            }?;
            return inner[length..].starts_with('\'').then_some(length + 2);
        }
        while let Some(at) = self.rest[from..].find([first, '\\', '\n']) {
            let at = from + at;
            let found = &self.rest[at..];
            if let Some(escaped) = found.strip_prefix('\\') {
                from = at + 1 + escaped.chars().next().map_or(0, char::len_utf8);
            } else if found.starts_with('\n') {
                if !multi {
                    return Some(at);
                }
                from = at + 1;
            } else if found.starts_with(quote) || quote == "[[" {
                return Some(at + quote.len());
            } else {
                from = at + 1;
            }
        }
        Some(self.rest.len())
    }

    /// `key:`, `key =` and `[section]` at the start of a line.
    fn data_key(&mut self, c: char) -> bool {
        let line = &self.rest[..self.line_length()];
        if c == '[' && self.language.names != "yaml yml" && !self.language.names.starts_with("json") && line.trim_end().ends_with(']') {
            self.take("k", line.len());
            return true;
        }
        if c == '-' && line[1..].starts_with(' ') {
            self.take("", 2);
            self.line_start = true;
            return true;
        }
        let colon = self.language.names.starts_with("yaml") || self.language.names.starts_with("json");
        let end = if colon { line.find(": ").or_else(|| line.trim_end().strip_suffix(':').map(str::len)) } else { line.find('=') };
        match end {
            Some(end) if !line.starts_with(['"', '\'', '{']) && !line[..end].contains(" #") => {
                self.take("p", end);
                self.take("", 1);
                self.line_start = false;
                true
            }
            _ => false,
        }
    }

    fn style(&mut self, c: char) {
        let end = self.rest.char_indices().skip(1).find(|(_, c)| !(is_word(*c) || *c == '-')).map_or(self.rest.len(), |(i, _)| i);
        let after = self.rest[end..].trim_start();
        let class = match c {
            '{' => {
                self.depth += 1;
                return self.take("", 1);
            }
            '}' => {
                self.depth = self.depth.saturating_sub(1);
                return self.take("", 1);
            }
            '@' | '!' => "k",
            '$' => "v",
            '#' if self.depth > 0 && self.rest[1..end].bytes().all(|b| b.is_ascii_hexdigit()) => "n",
            '.' | '#' | ':' if end > 1 && !after.starts_with(';') => "t",
            '-' if self.rest.starts_with("--") => "v",
            _ if !is_word(c) => return self.take("", c.len_utf8()),
            _ if self.rest[end..].starts_with('(') => "f",
            _ if self.depth > 0 && after.starts_with(':') => "p",
            _ if self.depth == 0 => "t",
            _ => "",
        };
        self.take(class, end);
    }

    fn tex(&mut self, c: char) {
        match c {
            '\\' => {
                let name = self.rest[1..].find(|c: char| !c.is_ascii_alphabetic()).map_or(self.rest.len(), |e| e + 1);
                let end = if name == 1 { 1 + self.rest[1..].chars().next().map_or(0, char::len_utf8) } else { name };
                self.take("k", end);
            }
            '$' => self.take("s", 1),
            '@' if self.line_start => {
                let end = self.rest.char_indices().skip(1).find(|(_, c)| !c.is_ascii_alphabetic()).map_or(self.rest.len(), |(i, _)| i);
                self.take("k", end);
            }
            '\'' | '"' => self.take("", 1),
            _ => {
                let end = self.rest.char_indices().skip(1).find(|(_, c)| "\\$%\n".contains(*c)).map_or(self.rest.len(), |(i, _)| i);
                self.take("", end);
            }
        }
    }
}
