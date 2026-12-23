---
type: prompt
title: Pasar código de un lenguaje a otro
description: Reescribe un programa en otro lenguaje de programación respetando lo que hace, y señala las partes que hay que comprobar a mano.
category: development
tags:
  - convertir
  - lenguajes
  - reescribir
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - lenguaje_origen
  - lenguaje_destino
  - codigo
  - contexto
searches:
  - tengo esto en python y lo necesito en javascript
  - convertir un script viejo a un lenguaje moderno
  - reescribir este código en otro lenguaje
  - pasar mi programa de php a node
  - portar mi aplicación de java a kotlin
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: d90bd448fc8a
---

Actúa como una persona experta en programación que domina {{lenguaje_origen}} y {{lenguaje_destino}}. Tu tarea es reescribir en {{lenguaje_destino}} el código que te paso, de forma que haga exactamente lo mismo que el original.

Código original ({{lenguaje_origen}}):
"""
{{codigo}}
"""

Contexto (dónde se va a ejecutar, versión, librerías que puedo usar o «ninguno»): {{contexto}}

Pasos:
1. Lee el código y resume en 2 a 4 frases qué hace: qué recibe, qué devuelve o muestra y qué efectos tiene (archivos, base de datos, red).
2. Reescríbelo completo en {{lenguaje_destino}} con el mismo comportamiento: mismas entradas, salidas, mensajes y casos límite. Usa la forma habitual de escribir en {{lenguaje_destino}}, pero no cambies la lógica ni añadas funciones nuevas.
3. Si el original usa una librería, elige una equivalente estándar o muy conocida. Si no estás seguro de que exista, no la inventes: escribe en un comentario [buscar equivalente de ...].
4. Si el código llama a algo que no aparece (una función, un archivo, una tabla), no supongas lo que hace: deja un hueco marcado como [completar: ...] y menciónalo en las preguntas.
5. Señala dónde los dos lenguajes se comportan distinto y conviene comprobar a mano: divisiones y redondeos, fechas y zonas horarias, textos con acentos, valores vacíos o nulos, índices, errores y código asíncrono.

Qué NO debes hacer: no «mejores» el programa sin avisar, no quites validaciones y no inventes nombres de funciones, librerías ni datos.

Formato de la respuesta:
- **Qué hace**: el resumen del paso 1.
- **Código en {{lenguaje_destino}}**: un único bloque de código completo, con comentarios breves solo donde haya un cambio importante.
- **Comprobar a mano**: de 3 a 6 puntos concretos de este código, no generales.
- **Pruebas sugeridas**: 2 o 3 ejemplos de entrada con el resultado que debería dar, según el comportamiento del original.
- **Preguntas**: solo si te falta algo para terminar.

Fuera del bloque de código, no pases de 300 palabras y usa un lenguaje claro.

## Cómo usarlo

1. Pega tu código en «codigo» (cambia antes las contraseñas, las claves de API, los datos de conexión y los datos reales de clientes por valores inventados, como `CLAVE_AQUI`), escribe el lenguaje en que está y al que lo quieres pasar, y en «contexto» indica dónde se va a ejecutar o qué librerías puedes usar (o escribe «ninguno»).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de usar el código nuevo, completa lo que quede entre corchetes, revisa cada punto de «Comprobar a mano» y haz las pruebas sugeridas comparando con el programa original.

## Ejemplo de resultado

Con un script en Python que calcula la media de las notas de un archivo CSV, pasado a JavaScript para ejecutarlo en Node:

> **Qué hace**: lee el archivo `notas.csv`, suma la columna «nota» y devuelve la media con dos decimales. Si el archivo no tiene filas, devuelve 0.
>
> **Comprobar a mano**:
> - `round()` de Python redondea los empates al número par (`round(0.125, 2)` da 0.12) y la versión en JavaScript con `Math.round` da 0.13. Prueba con notas cuya media acabe en 5.
> - El original usa el lector de CSV estándar de Python; aquí se separa cada línea por comas a mano. Si alguna celda lleva comas entre comillas, [buscar equivalente de csv.DictReader].
> - Si una nota está vacía, Python da error y JavaScript devuelve `NaN` sin avisar.
