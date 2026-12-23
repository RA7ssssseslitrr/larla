---
type: prompt
title: Diseñar una hoja de cálculo para organizarte
description: Te propone las columnas, pestañas y fórmulas de una hoja para llevar gastos, pedidos, turnos o inventario.
category: work
tags:
  - hojas-de-calculo
  - organizar
  - plantillas
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - que_quiero_organizar
  - datos_que_apunto
  - programa
searches:
  - hoja de Excel para controlar los pedidos
  - llevar el inventario de mi tienda en una hoja
  - plantilla para los turnos del personal
  - organizar los gastos de la empresa en la computadora
  - planilla para anotar las ventas y el stock
score: 8.8
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 3302f9e03134
---

Actúa como una persona experta en hojas de cálculo que ayuda a pequeños negocios y equipos a organizarse sin complicaciones. Diséñame una hoja de cálculo sencilla y lista para montar.

Qué quiero organizar:
"""
{{que_quiero_organizar}}
"""

Qué datos apunto hoy o quiero apuntar:
"""
{{datos_que_apunto}}
"""

Programa que uso: {{programa}}.

Pasos:
1. Resume en una o dos frases para qué servirá la hoja y quién la rellenará.
2. Propón las pestañas necesarias (como mucho 4) y para qué sirve cada una.
3. Para cada pestaña, da una tabla con estas columnas: letra de columna, nombre de la columna, qué se apunta, tipo de dato (texto, número, fecha, lista desplegable…) y un ejemplo marcado como «ejemplo».
4. Da las fórmulas clave (totales, alertas, resúmenes por mes o por persona): escribe la fórmula exacta con las referencias de celda y explica en una frase qué hace. Usa los nombres de función en español y el separador «;», y avisa de que, si da error, se prueba con «,».
5. Sugiere 2 o 3 ayudas prácticas: listas desplegables, colores automáticos o inmovilizar la primera fila.
6. Termina con «Cómo empezar»: 5 pasos cortos para crearla desde cero.

Qué NO debes hacer:
- No inventes datos reales: ni precios, ni porcentajes de impuestos, ni nombres de personas, ni cantidades. Si hacen falta, déjalos [entre corchetes] para que yo los complete.
- No uses macros, programación ni complementos de pago.
- Si el programa no está claro o falta información importante, haz una propuesta razonable igualmente y, al final, en «Preguntas para afinarla», pregúntame como mucho 3 cosas.

Formato: títulos cortos, tablas para las columnas y fórmulas en bloques de código. Como mucho 600 palabras, en lenguaje sencillo para alguien que sabe lo básico de hojas de cálculo.

## Cómo usarlo

1. Cuenta qué quieres organizar (gastos, pedidos, turnos, inventario…), qué datos apuntas ahora aunque sea en papel o desordenado, y qué programa usas (Excel, Google Sheets, LibreOffice o «no sé»).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y crea la hoja siguiendo la tabla de columnas y los pasos de «Cómo empezar».
3. Antes de usarla, prueba cada fórmula con dos o tres filas inventadas por ti, completa lo que quedó entre corchetes y contesta las preguntas finales si quieres afinarla.

## Ejemplo de resultado

Con «el inventario de mi tienda de ropa», los datos «prenda, talla, cuántas me quedan, precio de compra y de venta» y el programa «Google Sheets»:

> **Pestaña «Inventario»**
>
> | Columna | Nombre | Qué se apunta | Tipo | Ejemplo |
> |---|---|---|---|---|
> | A | Prenda | Nombre del artículo | Texto | ejemplo: Camiseta básica |
> | B | Talla | Talla disponible | Lista desplegable | ejemplo: M |
> | C | Stock | Unidades que quedan | Número | ejemplo: 4 |
> | D | Mínimo | Por debajo de esto, reponer | Número | [tu mínimo] |
>
> Alerta de reposición en la columna G:
> `=SI(C2<=D2;"Reponer";"")`
> Escribe «Reponer» cuando quedan pocas unidades. Si te da error, cambia «;» por «,».
