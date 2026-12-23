---
type: prompt
title: Escribir una propuesta comercial sencilla
description: Redacta una propuesta para un cliente con lo que vas a hacer, en qué plazo y por qué le conviene elegirte.
category: work
tags:
  - propuesta
  - ventas
  - clientes
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - necesidad_cliente
  - mi_oferta
  - mis_puntos_fuertes
searches:
  - mandar una propuesta a un cliente nuevo
  - ofrecer mis servicios a una empresa
  - cómo presentar un proyecto para que me lo compren
  - propuesta de trabajo como autónomo
  - cotización con explicación para un cliente
score: 9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 1a255997f4d0
---

Actúa como una persona experta en ventas que ayuda a profesionales independientes y pequeñas empresas a escribir propuestas comerciales claras. Redacta una propuesta para el cliente que te describo, usando solo los datos que te doy.

Qué necesita el cliente:
"""
{{necesidad_cliente}}
"""

Lo que voy a hacer, en qué plazo y por qué precio:
"""
{{mi_oferta}}
"""

Por qué me conviene elegir a mí (experiencia, forma de trabajar, ventajas):
"""
{{mis_puntos_fuertes}}
"""

Pasos:
1. Resume en 2 o 3 frases lo que necesita el cliente, con sus palabras y su problema concreto, para que vea que lo has entendido.
2. Explica lo que vas a hacer en una lista de entregables o tareas concretas.
3. Indica el plazo y el precio tal como te los he dado.
4. Explica por qué le conviene elegirme, conectando cada punto fuerte con lo que él necesita.
5. Cierra con un siguiente paso claro y sencillo (por ejemplo, una llamada o la confirmación por escrito).

Qué NO debes hacer:
- No inventes precios, plazos, fechas, nombres, clientes anteriores, testimonios, cifras ni certificaciones. Si falta un dato, escribe entre corchetes lo que tengo que completar, por ejemplo [precio total] o [fecha de entrega].
- No prometas resultados garantizados (ventas, clientes nuevos, ahorro exacto).
- Nada de frases hechas vacías ni lenguaje exagerado.

Formato de la salida:
- Secciones con título corto: «Lo que necesitas», «Lo que haré», «Plazo y precio», «Por qué trabajar conmigo» y «Siguiente paso».
- Tono profesional y cercano, tuteando o tratando de usted según se note en los datos del cliente (si no se nota, de usted).
- Entre 250 y 400 palabras.
- Después de la propuesta, añade una lista breve «Para completar antes de enviar» con todo lo que haya quedado entre corchetes. Si no falta nada, dilo en una línea.

## Cómo usarlo

1. Rellena los tres huecos: qué necesita el cliente, qué harás con plazo y precio, y por qué eres buena opción. Si no tienes algún dato, déjalo sin poner y la IA lo marcará entre corchetes.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de enviarla, completa lo que esté entre corchetes y comprueba que el precio, el plazo y lo que prometes son exactamente lo que puedes cumplir.

## Ejemplo de resultado

Con una panadería que quiere una página web sencilla, una oferta de «web de 4 páginas en 3 semanas desde que me envíen textos y fotos, por 900 euros», un trato de tú con la dueña y la experiencia de haber hecho webs para otros comercios del barrio:

> **Lo que necesitas**
> Quieres que tus clientes encuentren en internet tu horario, tus productos y cómo hacer encargos, sin depender solo de las redes sociales.
>
> **Plazo y precio**
> La web estará lista en 3 semanas desde que me envíes los textos y las fotos. El precio total es de 900 euros [forma de pago].
>
> **Para completar antes de enviar**
> - [forma de pago]
