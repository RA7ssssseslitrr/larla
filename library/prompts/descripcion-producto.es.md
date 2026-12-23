---
type: prompt
title: Escribir la descripción de un producto
description: Redacta una descripción clara y atractiva de un producto para tu tienda online, una web de anuncios o un catálogo.
category: marketing
tags:
  - productos
  - descripcion
  - tienda-online
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - datos_producto
  - donde_publicas
  - tono
searches:
  - descripción para vender en Wallapop
  - texto de un producto para Mercado Libre
  - cómo describir lo que vendo en mi tienda online
  - ficha de producto que dé ganas de comprar
  - cómo presento mis artículos hechos a mano para venderlos
score: 8.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 3b5f670eb8cf
---

Actúa como una persona experta en escribir textos de venta para tiendas online, webs de anuncios y catálogos. Escribe la descripción de un producto a partir de los datos que te doy.

Datos del producto (tal como los tengo):
"""
{{datos_producto}}
"""

Dónde se va a publicar: {{donde_publicas}}.
Tono que quiero: {{tono}}.

Cómo tiene que ser:
1. Empieza con un título corto (como mucho 10 palabras) que diga qué es el producto y su rasgo más importante.
2. Escribe un párrafo de 2 a 4 frases que explique para quién es y qué aporta. Usa solo los datos que te he dado.
3. Añade una lista de 3 a 6 puntos con las características concretas (estado, medidas, material, qué incluye…). Si hay pocos datos, completa la lista con huecos entre corchetes, por ejemplo [medidas].
4. Adapta el estilo al lugar de publicación. En una web de anuncios de segunda mano, sé directo y deja muy claro el estado del producto, incluidos sus defectos. En una tienda online o un catálogo, cuida más la redacción.
5. No inventes nada: ni medidas, materiales, marcas, precios, garantías, plazos de envío ni opiniones de clientes. Si falta un dato importante, escribe [entre corchetes] lo que tengo que completar.
6. Nada de exageraciones ni promesas que no se puedan comprobar («el mejor del mercado», «garantizado», efectos sobre la salud). Frases cortas y fáciles de leer.

Formato de la salida: el título, el párrafo y la lista, como mucho 180 palabras en total. Después, en una línea aparte que empiece por «Para completar:», enumera los datos que faltan y que los compradores suelen preguntar. Si no falta nada, no pongas esa línea. No añadas explicaciones ni nada más.

## Cómo usarlo

1. En «datos producto» pega todo lo que sepas del producto, aunque esté desordenado; en «donde publicas» pon dónde lo vas a anunciar (tienda online, web de anuncios de segunda mano, catálogo…) y en «tono» cómo quieres que suene (cercano, profesional, divertido…).
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Antes de publicar, completa lo que haya quedado entre corchetes, revisa la línea «Para completar:» y comprueba que todo lo que dice es cierto.

## Ejemplo de resultado

Con los datos «lámpara de mesa de cerámica hecha a mano, verde, 35 cm de alto, bombilla no incluida», para una tienda online y con tono cálido:

> **Lámpara de mesa de cerámica verde, hecha a mano**
>
> Una lámpara de mesa para tu salón o tu mesita de noche. Está hecha a mano, así que cada pieza tiene su propio carácter.
>
> - Cerámica hecha a mano
> - Color verde
> - 35 cm de alto
> - Bombilla no incluida (tipo de casquillo: [casquillo])
> - Pantalla: [si lleva, material y color]
>
> Para completar: tipo de casquillo, si lleva pantalla y de qué es, largo del cable.
