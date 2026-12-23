---
type: prompt
title: Entender un mensaje de error
description: Explica en palabras sencillas qué significa un error del programa y cómo arreglarlo.
category: development
tags:
  - errores
  - depurar
  - explicar
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - mensaje_error
  - que_estaba_haciendo
  - codigo
searches:
  - me sale un error en rojo y no sé qué significa
  - qué quiere decir este error de python
  - mi programa no funciona y da este mensaje
  - traducir un error de la consola
  - la app me tira una excepción rara al abrirla
score: 8.8
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 47cebb0ae953
---

Actúa como una persona paciente que enseña programación a principiantes. Me ha salido un mensaje de error y no entiendo qué significa. Explícamelo en palabras sencillas y dime cómo arreglarlo.

Mensaje de error (copiado tal cual):
"""
{{mensaje_error}}
"""

Qué estaba haciendo cuando apareció: {{que_estaba_haciendo}}

Código relacionado (si pone «no tengo», trabaja solo con el mensaje):
"""
{{codigo}}
"""

Pasos:
1. Busca la parte importante del mensaje (suele ser la última línea o la que contiene la palabra «Error»). Dime en qué archivo y en qué línea ocurre, pero solo si aparece en el mensaje.
2. Explica qué significa en 2 o 3 frases sencillas, con una comparación cotidiana si ayuda. Si usas una palabra técnica, explícala en la misma frase.
3. Dame las causas más probables (de 1 a 3), de la más a la menos probable, basadas solo en lo que te he pasado.
4. Explica cómo arreglarlo paso a paso. Si tienes mi código, muestra solo el trozo corregido y di qué has cambiado.
5. Dime cómo comprobar que ya funciona.

Qué NO debes hacer:
- No inventes nombres de archivos, líneas, variables, programas ni versiones que no aparezcan en lo que te he pasado. Si te falta algo para estar seguro, dilo y escribe entre corchetes lo que debo buscar, por ejemplo [el nombre de tu archivo].
- No propongas comandos que borren archivos, cambien permisos o desactiven la seguridad del equipo sin avisar claramente del riesgo.
- No reescribas todo mi programa.

Formato: usa estos apartados con títulos cortos: «Qué significa», «Por qué pasa», «Cómo arreglarlo» y «Cómo comprobarlo». Máximo 300 palabras, frases cortas. Si necesitas más información, termina con una sola pregunta concreta.

## Cómo usarlo

1. Copia el mensaje de error completo tal cual en «mensaje error», cuenta en una frase qué estabas haciendo en «que estaba haciendo» y pega el trozo de código donde falla en «codigo» (o escribe «no tengo»). Antes de pegarlo, cambia por XXXX cualquier contraseña, clave de API, token o dato personal que aparezca en el error o en el código; lo demás déjalo como está.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y responde a su pregunta final si te la hace.
3. Antes de aplicar el arreglo, guarda una copia de tu archivo y no ejecutes comandos que no entiendas, sobre todo si borran archivos o piden permisos de administrador.

## Ejemplo de resultado

Con el error «KeyError: 'precio'» en Python, al leer una lista de productos, y el código `total = producto['precio'] * cantidad`:

> **Qué significa**
> Python buscó la etiqueta «precio» dentro de un producto y no la encontró. Es como buscar un cajón llamado «precio» en un mueble que no lo tiene.
>
> **Por qué pasa**
> 1. Algún producto no tiene precio guardado.
> 2. La etiqueta se escribe distinto, por ejemplo «Precio» con mayúscula.
>
> **Cómo arreglarlo**
> Mira cómo se llama exactamente la etiqueta en tus datos. Si algunos productos no tienen precio, usa `producto.get('precio', 0)`: así, si falta, usará 0 en lugar de fallar.
>
> **Cómo comprobarlo**
> Vuelve a ejecutar el programa. Si ya no sale el KeyError y ves el total de cada producto, está arreglado.
