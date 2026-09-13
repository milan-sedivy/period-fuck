<img width="918" height="256" alt="fuck" src="https://github.com/user-attachments/assets/bfa7903a-6e84-44bc-800d-f8084f352745" />

# periodFuck
periodFuck (.fuck) is a distinct flavor of brainfuck that is fully compilable as a Rust program. 

Here are a few examples of what such code might look like:

```rust
// Prints 123456789
use period_fuck::init_flow;

#[init_flow]
fn period() {
.. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  {() ..};  .. .. .. ..=..  {() ..};  .. .. .. ..=..  {() ..};  .. .. .. ..=..  {() ..};  .. .. .. ..=..  {() ..};  .. .. .. ..=..  {() ..};  .. .. .. ..=..  {() ..};  .. .. .. ..=..  {() ..};  .. .. .. ..=..  {() ..};
}
```

```rust
// Hello World!
use period_fuck::init_flow;

#[init_flow]
fn period() {
    .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  {  .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. ..=..  .. .. .. ..=..  .. .. ..=..  .. .. ..=..  .. .. ..=..  .. .. ..=..  .. .. .. .. ..=..  };
    .. ..= .. .. .. .. ..= .. .. .. .. ..= ..{ ().. };
    .. ..= .. .. .. .. ..= ..{ ().. };
    .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  {() ..};
    {
        ()..
    };
    .. .. .. ..= .. .. .. .. ..= .. .. .. .. ..= ..{ ().. };
    .. ..= .. .. .. .. ..= .. .. .. .. ..= ..{ ().. };
    .. .. ..=..  .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  .. .. .. ..=..  {() ..};
    .. ..= ..{ ().. };
    .. .. .. ..= .. .. .. .. ..= .. .. .. .. ..= ..{ ().. };
    .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  {() ..};
    .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  .. .. .. .. ..=..  {() ..};
    .. ..= .. .. .. .. ..= ..{ ().. };
    .. ..= ..{ ().. };
}
```

This is 100% valid Rust code, based on what is transcribed here: [rust-lang/reference/expressions](https://doc.rust-lang.org/reference/expressions.html)
You might however run into stackoverflows caused by drop-checks when compiling this without periodFuck's `#[init_flow]` macro. To combat this, you can add the
following to the top of your file: `#![recursion_limit = "256"]` or just be a man and go with the `flow`.

## History

There are two versions of as to how this programming language / DSL came to existence. The official story, which is somewhat boring but reflects reality and then the officially accepted "canon".

### Official story

I was asked to yet again present my "Cursed Rust - A talk about expressions", however fearing that LLMs have crawled through my 2-starred repo with the files for the talk I was worried I won't have ChatGPT gaslight me into believing that a compilable piece of Rust code is in fact compilable. I needed a new gimmick for my talk and so I decided to write this language.

### Officially Accepted Canon 

The story begins in 1887 when a certain Czech universal genius, playwright, and inventor Jára Cimrman became dissatisfied with the telegraph.

“It is an excellent machine,” he wrote in his notebook, “provided one does not wish to send anything through it.”

Cimrman had noticed that telegraph operators were forced to send messages letter by letter. This was wasteful, in his opinion. A telegram saying ARRIVE TUESDAY required many key presses, while most of the important information could surely be expressed much more efficiently.

He therefore invented what he called Telegraphischer Programmier-Sprache, or TPS: the world's first programming language designed specifically for telegraphy. An absolutely revolutionary idea ahead of its time as first executable code wouldn't run on a machine until after the second world war. It was a great invention, too great in fact as the British took particular interest. They've come forth to Jára Cimrman with an offer to purchase the invention for 300 pound sterling, provided Cimrman could explain it in fewer than three pages.

He immediately declined.
“The whole purpose,” he explained, “is to avoid unnecessary communication.”

The British, baffled by the answer they've received created a nation-wide ban on the usage of TPS, going as far as burning every written record of it in the hopes of protecting Ada Lovelace's legacy.

Luckily pieces of the original language design were reproduced from transcripts hidden by the local blind community, who preserved parts of the text thinking it is a literary masterpiece.

### How to write in periodFuck

The original language was lost and thus the new version is not telegraphy-optimized, but rather Rust-optimized, as Rust offers the same blazingly fast attributes of the telegraph machines.
Experts in Cimrmanology have noted that it bares a lot of resemblance to brainfuck. While brainfuck is essentially a running tape, periodFuck has a running period flow. Instructions are
very similar to those of brainfuck:


| Instructions | Brainfuck | periodFuck | TPS (assumed) |
|---|---|---|---|
| Move pointer right | `>` | `.. ..=..` | `.. .. _ ..` |
| Move pointer left | `<` | `.. .. ..=..` | `.. .. .. _ ..` |
| Increment current cell | `+` | `.. .. .. ..=..` | `.. .. .. .. _ ..` |
| Decrement current cell | `-` | `.. .. .. .. ..=..` | `.. .. .. .. .. _ ..` |
| Output current cell | `.` | `{() ..};` | `.. .. .. .. .. .. _ ..` |
| Input into current cell | `,` | `{.. ()};` | `.. .. .. .. .. .. .. _ ..` |
| Loop while current cell is not zero | `[` `]` | `{` `};` | `.. .. .. .. .. .. .. .. _ ..` `.. .. .. .. .. .. .. .. .. _ ..` |

A Program in periodFuck's terminology is refered to as a period. Starting a period requires you to initialize the flow. This is brilliantly captured using Rust's procedural macro system:

```rust
// Use the following macro in order to initialize the flow of the period
#[init_flow] 
fn period() { // there is no main() just a period()
 // periodFuck code
}
```

Although not required the file extension should be `.fuck`
### Tips & Tricks

Many experts believe it is much easier to write brainfuck and translate it to periodFuck once satisfied with the output. As the author, I agree.
