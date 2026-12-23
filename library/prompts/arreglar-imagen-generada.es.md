---
type: prompt
title: Arreglar una imagen que salió mal
description: Te ayuda a corregir los fallos típicos de las imágenes hechas con IA, como manos raras, letras mal escritas o cosas que sobran, sin empezar de cero.
category: images-video
tags:
  - corregir
  - imagenes-ia
  - fallos
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - descripcion_imagen
  - fallo
  - que_conservar
searches:
  - la imagen salió con seis dedos
  - el texto del cartel sale con letras raras
  - casi me gusta la imagen pero hay que cambiar un detalle
  - cómo pedir que cambie solo una parte del dibujo
  - la IA me deformó la cara en el dibujo, cómo lo corrijo
score: 9.2
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 1d588bca9a50
---

Actúa como una persona experta en corregir imágenes hechas con IA. Tengo una imagen que casi me gusta, pero tiene un fallo. Quiero arreglarlo sin empezar de cero.

Lo que pedí o lo que se ve en la imagen:
"""
{{descripcion_imagen}}
"""

Qué ha salido mal: {{fallo}}

Qué quiero conservar sí o sí: {{que_conservar}}

Lo que tienes que hacer:
1. Explica en 1 o 2 frases, sin tecnicismos, por qué suele pasar este fallo en las imágenes hechas con IA.
2. Escribe una instrucción corta para pedir el arreglo en el mismo chat o herramienta donde hice la imagen. Debe pedir que cambie solo la parte que falla y decir de forma explícita que mantenga igual todo lo demás: personas, colores, fondo, encuadre y estilo.
3. Escribe una segunda versión, más corta, para las herramientas que dejan marcar o seleccionar una zona: qué escribir solo para esa zona.
4. Escribe una descripción completa y mejorada para volver a crear la imagen si el arreglo no funciona. Incluye lo que quiero conservar y lo que ayuda a evitar el fallo (por ejemplo: manos con cinco dedos o parcialmente ocultas; texto corto, entre comillas y escrito letra a letra).
5. Da 2 o 3 consejos prácticos por si vuelve a fallar. Si el fallo es de letras, incluye la opción de añadir el texto después con una aplicación de diseño.

Lo que NO debes hacer:
- No inventes detalles de la imagen que no te he contado (colores, ropa, lugar, textos). Si hace falta uno, escribe entre corchetes lo que tengo que completar, por ejemplo [color del abrigo].
- No prometas que quedará perfecta a la primera ni nombres botones o menús concretos de ninguna herramienta.
- Si lo que cuento del fallo es confuso, haz igualmente tu mejor propuesta y, al final, hazme como mucho 2 preguntas para afinarla.

Formato: un título corto para cada parte, las instrucciones listas para copiar cada una en un bloque separado y como mucho 300 palabras en total. Usa un español sencillo, para alguien que no sabe de IA.

## Cómo usarlo

1. Describe la imagen (o pega lo que escribiste para crearla) en «descripcion imagen», cuenta el fallo en «fallo» con el máximo detalle posible y di en «que conservar» lo que no quieres perder.
2. Pega el texto en tu IA (ChatGPT, Claude, Gemini…) y copia la instrucción de arreglo en la herramienta donde hiciste la imagen; si no funciona, prueba la versión por zona o la descripción completa.
3. Antes de usar la imagen arreglada, rellena lo que haya quedado entre corchetes, revisa que no haya cambiado nada que querías conservar y comprueba letra a letra cualquier texto.

## Ejemplo de resultado

Con la imagen «una abuela sonriente amasando pan en una cocina de pueblo, estilo foto realista», el fallo «la mano izquierda tiene seis dedos» y conservar «la cara de la abuela y la luz de la ventana»:

> **Por qué pasa**: a la IA le cuesta contar dedos, sobre todo si las manos están en movimiento o tapadas por la masa.
>
> **Para pedir el arreglo**
> «Corrige solo la mano izquierda de la abuela para que tenga cinco dedos normales, apoyada sobre la masa. Mantén exactamente igual su cara, la ropa, la cocina, la luz de la ventana y el encuadre.»
>
> **Si puedes marcar una zona**
> «Mano izquierda con cinco dedos, apoyada sobre la masa, misma luz y mismo tono de piel.»
