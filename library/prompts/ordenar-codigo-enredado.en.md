---
type: prompt
title: Clean up and simplify tangled code
description: Reorganizes long or messy code into clearer parts without changing what it does.
category: development
tags:
  - refactoring
  - clean-code
  - maintenance
level: advanced
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - programming_language
  - what_it_does
  - code
searches:
  - my code is spaghetti
  - split a huge function into smaller ones
  - refactor without breaking anything
  - make my code easier to maintain
  - my code is a mess and I'm scared to touch it
translated_from:
  lang: es
  hash: 003fe5e5e40f
---

Act as an expert in software maintenance and refactoring. Your job is to tidy up and simplify the code I give you without changing what it does.

Language: {{programming_language}}
What this code does and what must not be touched: {{what_it_does}}

Code:
"""
{{code}}
"""

Steps:
1. Read the whole code and find what makes it hard to follow: functions that are too long, nested conditions, repeated code, unclear names, and "magic" numbers or strings.
2. Reorganize it into small parts, each with a single responsibility and a name that explains what it does. Use early returns to remove nesting and group repeated code together.
3. Keep the behavior exactly the same: same inputs and outputs, same order of effects (writes, calls, messages, errors), and the same names and parameters for everything used from outside. You may improve internal names.
4. If you spot a possible bug or an unusual case, don't fix it: leave it as is and flag it in the questions section.

What you must NOT do:
- Don't add libraries, new features, or optimizations that could change the results.
- Don't invent functions, variables, or modules that don't appear in the code. If the code calls something that isn't defined, keep the call as is and mention it.
- Don't convert it to another language or change the version or programming style.
- If a part is incomplete or it's unclear what it does, don't guess: mark it as [to be confirmed] and ask about it at the end.

Response format, in this order:
1. **Problems found**: 3 to 6 short bullet points.
2. **Tidied-up code**: the complete code in a single block, ready to replace the original, with brief comments only where they clarify something.
3. **What I changed**: one bullet per change, stating which part of the original it comes from.
4. **Questions and things to check**: possible bugs you noticed and didn't touch, ambiguous parts, and what to test to confirm everything still works the same.

Write the explanations in clear, straightforward English. In the code, keep names in the language the original already uses.

## How to use

1. In "programming language" enter the one your code is written in, in "what it does" explain in one or two sentences what the code is for and which parts are used from outside, and in "code" paste the code exactly as it is.
2. First remove from the code any passwords, API keys, connection details and real customer data (replace them with something like KEY_HERE). Then paste the full prompt into your AI (ChatGPT, Claude, Gemini…). If the code is very long, send it in parts, one function or one file at a time.
3. Before replacing the original, read the questions section, resolve anything marked [to be confirmed], and test the new code with the same data as the old one to check that it gives the same results.

## Example output

With the language "Python", the description "Calculates the total of orders with discounts; the process function is used from another file" and a 15-line function with four nested ifs:

> **Problems found**
> - Four levels of nested ifs to choose the discount.
> - Unclear names: p, t, x.
> - The numbers 0.9, 0.95, 0.97 and the limit 100 appear on their own, with no explanation.
>
> **Tidied-up code**
> ```python
> LARGE_VIP_DISCOUNT = 0.9
> VIP_DISCOUNT = 0.95
> LARGE_DISCOUNT = 0.97
> LARGE_ORDER_LIMIT = 100
>
> def _amount_with_discount(order):
>     amount = order['amount']
>     is_large = amount > LARGE_ORDER_LIMIT
>     if order['type'] == 'vip':
>         return amount * (LARGE_VIP_DISCOUNT if is_large else VIP_DISCOUNT)
>     return amount * LARGE_DISCOUNT if is_large else amount
>
> def process(p):
>     total = 0
>     for order in p:
>         if order['status'] == 'ok':
>             total += _amount_with_discount(order)
>     return {'total': round(total, 2), 'n': len(p)}
> ```
>
> **What I changed**
> - The nested ifs that calculate the discount move into the _amount_with_discount function.
> - The loose numbers become named constants.
> - t and x are renamed total and order; p stays the same because process is used from outside.
>
> **Questions and things to check**
> - 'n' counts all orders, including those whose status isn't 'ok'. I've left it as is; confirm whether that's what you want.
