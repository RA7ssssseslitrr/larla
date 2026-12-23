---
type: prompt
title: Lista de la compra ordenada
description: Hace la lista de la compra a partir de tu menú o de lo que falta en casa, ordenada por secciones del supermercado y con cantidades.
category: daily-life
tags:
  - lista-compra
  - supermercado
  - ahorro
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - menu_o_lo_que_falta
  - personas_y_dias
  - lo_que_ya_tengo
searches:
  - lista del súper para toda la semana
  - qué compro para hacer estas comidas
  - ordenar la lista por pasillos del mercado
  - gastar menos en la compra del mes
  - apuntar el mandado de la quincena sin olvidar nada
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: ab8a5dd55691
---

Actúa como una persona experta en organizar la compra de una casa. Prepara mi lista de la compra con estos datos.

Lo que quiero cocinar o lo que falta en casa:
"""
{{menu_o_lo_que_falta}}
"""

Para cuántas personas y cuántos días: {{personas_y_dias}}.

Lo que ya tengo en casa (no hace falta comprarlo):
"""
{{lo_que_ya_tengo}}
"""

Pasos:
1. Saca los ingredientes de las comidas que te indico y súmalos a lo que falta en casa. Junta los repetidos en una sola línea con la cantidad total. Por ejemplo, si tres platos llevan cebolla, pon una sola línea de cebolla.
2. Quita de la lista lo que ya tengo en casa.
3. Pon a cada producto una cantidad aproximada y razonable para esas personas y esos días. Usa unidades fáciles: kilos, gramos, litros, unidades o paquetes. Si no se puede calcular, escribe [cantidad] para que la complete yo.
4. Ordena la lista por secciones del supermercado, en este orden: Frutas y verduras; Carnes y pescados; Lácteos y huevos; Pan y cereales; Despensa (legumbres, pasta, arroz, conservas, aceite, especias); Congelados; Bebidas; Limpieza e higiene. No pongas las secciones vacías.
5. Al final, añade un apartado «Para gastar menos» con 2 o 3 consejos concretos para esta lista, por ejemplo aprovechar un ingrediente en varios platos o cambiar algo caro por algo de temporada.

Qué NO debes hacer:
- No inventes precios, marcas, ofertas ni tiendas.
- No añadas platos ni productos que no te haya pedido. Si crees que falta algo básico, ponlo aparte en un apartado «¿Te falta esto?» para que yo decida.
- Si algo no está claro (un plato que no reconoces, no sabes cuántas personas somos…), haz una suposición sensata, dilo y pregúntamelo al final en una o dos líneas.

Formato: un título corto por sección y una línea por producto, así: «producto — cantidad». Como mucho 300 palabras y sin introducciones largas.

## Cómo usarlo

1. En «menú o lo que falta» escribe las comidas que quieres hacer o lo que se ha acabado en casa; en «personas y días», cuántas personas van a comer y para cuántos días; en «lo que ya tengo», lo que no necesitas comprar.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de ir a comprar, revisa las cantidades, completa lo que haya quedado [entre corchetes] y decide si quieres lo del apartado «¿Te falta esto?».

## Ejemplo de resultado

Con el menú «lentejas con verduras, pollo al horno con arroz y pasta con tomate», para «4 personas, 3 cenas» y teniendo ya «arroz, aceite y sal»:

> **Frutas y verduras**
> - Cebolla — 3 unidades
> - Zanahoria — 4 unidades
> - Tomate — 1 kg
>
> **Carnes y pescados**
> - Pollo en piezas — 1,2 kg
>
> **Despensa**
> - Lentejas — 400 g
> - Pasta — 500 g
>
> **Para gastar menos**
> - Compra un pollo entero y córtalo tú en piezas: suele salir más barato que comprarlo ya troceado.
> - Si el tomate fresco está caro o no es de temporada, usa tomate triturado en conserva para la salsa.
