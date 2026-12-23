# Başlık: Türkçe karakterler ğüşıöç İĞÜŞ

Setext and nested lists, 日本語テキスト, العربية, emoji 👩‍🔬.

1. First
   1. Second level
      - Third level with `code`
2. Another

   With a paragraph.

> [!TIP]
> Use the short cable.

> [!IMPORTANT]
> Back up first.

> [!WARNING]
> High voltage.

> [!CAUTION]
> Do not open while it runs.

```mermaid
flowchart LR
    A[Read sensor] --> B{Dry?}
    B -- yes --> C[Open valve]
    B -- no --> D[Sleep 1 h]
    C --> D
```

```mermaid
sequenceDiagram
    participant S as Sensor
    participant H as Hub
    S->>H: moisture 41 %
    H-->>S: ok
```

```rust
/// A line.
#[derive(Debug)]
pub struct Line<'a> { text: &'a str, width: f32 }

impl<'a> Line<'a> {
    pub fn new(text: &'a str) -> Self { Self { text, width: 1.5e3 } } // 'x' "s"
}
```

```json
{ "name": "box", "count": 3, "ok": true, "list": [null, "a\"b"] }
```

```yaml
name: box   # comment
on:
  push:
    branches: [main]
  url: https://example.com
```

```html
<a href="x" class='y'>text &amp; more</a> <!-- note -->
```

```css
.card:hover > a { color: #ff8800; margin: 0 auto; --gap: 4px; }
```

```bash
# install
for f in *.md; do echo "$f ${HOME}" | sed 's/a/b/'; done
```

```diff
@@ -1,2 +1,2 @@
-old line
+new line
 same
```

```sql
SELECT name, COUNT(*) FROM box WHERE id = 'x' GROUP BY name; -- all
```

![Build status](https://example.com/badge.svg) ![](images/missing.png) ![Drawing](images/drawing.svg)

<details open><summary>More</summary>

Text **inside** details.

</details>

<div align="center">

### Centered heading

</div>

$$
\begin{pmatrix} a & b \\ c & d \end{pmatrix}^{-1} = \frac{1}{ad-bc}\begin{pmatrix} d & -b \\ -c & a \end{pmatrix}
$$

Costs $5 and $10, not math. Bad math: $\frac{1$.

Term with a [local file](other.md), a [web page](https://example.com/a?b=c&d=e) and a [heading](#centered-heading).

---

###### Small heading

Line with hard break  
next line. H<sub>2</sub>O and x<sup>2</sup>, <mark>marked</mark>.
