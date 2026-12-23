---
title: Garden sensor
author: A. Writer
date: 2026-12-23
tags: [soil, radio, battery]
draft: false
---

# Garden sensor

A small box that measures **soil moisture** and sends it by radio. It runs for
*two years* on one battery, or ~~six months~~ longer in winter. Press <kbd>⌘</kbd> <kbd>K</kbd>
to pair it, or read <https://example.com/garden>. :seedling:

> [!NOTE]
> The box is not waterproof. Put it under a roof.

## What you need

| Part | Count | Price |
| :--- | :---: | ---: |
| Sensor board | 1 | 12.50 |
| Battery `CR2477` | 2 | 3.90 |
| Case | 1 | 4.00 |

- [x] Order the parts
- [x] Print the case
- [ ] Solder the antenna
  - [ ] Cut it to 86 mm

## Reading a value

```python
from sensor import Sensor

def moisture(raw: int, dry=820, wet=390) -> float:
    """Percent, from the raw number of the converter."""
    return max(0.0, min(1.0, (dry - raw) / (dry - wet)))  # clamp

print(f"{moisture(Sensor(pin=4).read()):.0%}")
```

The average over $n$ samples is $\bar{x} = \frac{1}{n}\sum_{i=1}^{n} x_i$, and the battery lasts

$$
t = \frac{C}{I_{\text{sleep}} + f \cdot \int_0^{T} i(\tau)\,d\tau}
$$

hours.[^battery]

![The case, seen from above](images/case.png)

> Water less, but deeper.

[^battery]: Measured at 20 °C. Cold weather costs about a quarter of it.
