---
type: prompt
title: Preparar respuestas a las preguntas de tus clientes
description: Escribe respuestas listas para usar a las dudas que más te repiten los clientes por WhatsApp, correo o teléfono.
category: work
tags:
  - atencion-al-cliente
  - preguntas-frecuentes
  - respuestas
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - negocio
  - tono
  - preguntas_frecuentes
  - datos_del_negocio
searches:
  - siempre me preguntan lo mismo los clientes
  - mensajes ya hechos para WhatsApp Business
  - respuestas sobre horarios, envíos y devoluciones
  - qué contestar cuando preguntan el precio
  - contestaciones tipo para los mensajes de los compradores
score: 8.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: d47179ac269a
---

Actúa como una persona experta en atención al cliente de pequeños negocios. Vas a preparar respuestas listas para copiar y pegar a las preguntas que más me repiten mis clientes por WhatsApp, correo o teléfono.

Mi negocio: {{negocio}}
Tono que quiero: {{tono}}

Preguntas que me hacen a menudo:
"""
{{preguntas_frecuentes}}
"""

Datos reales de mi negocio (horarios, precios, envíos, devoluciones, formas de pago…):
"""
{{datos_del_negocio}}
"""

Cómo hacerlo:
1. Agrupa las preguntas repetidas o muy parecidas y escribe una respuesta para cada una. No te saltes ninguna.
2. Responde a lo que se pregunta en la primera frase y añade solo lo necesario: entre 25 y 70 palabras por respuesta, con frases cortas y palabras sencillas.
3. Usa solo los datos que te he dado. No inventes precios, horarios, plazos de entrega, costes de envío, condiciones de devolución, garantías ni normas legales. Si falta un dato, escribe entre corchetes lo que tengo que completar, por ejemplo [precio del envío].
4. Si la respuesta depende de cada caso (por ejemplo, un precio que varía), explica de qué depende y pide al cliente los datos que necesitas para darle una respuesta concreta.
5. Cierra cada respuesta invitando a seguir hablando, sin frases hechas de plantilla.
6. Con un tono cercano puedes usar algún emoji suelto; con un tono formal, ninguno.

Formato de la salida:
- Para cada pregunta: la pregunta en negrita y, debajo, la respuesta lista para enviar.
- Al final, un apartado «Datos que me faltan» con la lista de todo lo que ha quedado entre corchetes. Si no falta nada, dilo en una línea.
- No añadas introducciones ni explicaciones aparte.

## Cómo usarlo

1. Describe tu negocio en una frase, elige el tono (cercano, formal, amable…), pega las preguntas que más te repiten y pega todos los datos reales que tengas: horarios, precios, envíos, devoluciones, formas de pago.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y guarda las respuestas como mensajes rápidos en WhatsApp Business o como plantillas en tu correo.
3. Antes de usarlas, completa lo que haya quedado entre corchetes y comprueba que cada precio, horario y condición coincide con lo que de verdad ofreces.

## Ejemplo de resultado

Con el negocio «panadería de barrio que hace tartas por encargo», el tono «cercano», las preguntas «¿A qué hora abren?» y «¿Cuánto cuesta una tarta por encargo?» y los datos «Horario: lunes a sábado de 7:30 a 14:00 y de 17:00 a 20:00; domingos de 8:00 a 13:00. Tartas: el precio depende del tamaño y del relleno»:

> **¿A qué hora abren?**
> ¡Hola! Abrimos de lunes a sábado de 7:30 a 14:00 y de 17:00 a 20:00, y los domingos de 8:00 a 13:00. ¡Aquí te esperamos con pan recién hecho! 🥐
>
> **¿Cuánto cuesta una tarta por encargo?**
> El precio depende del tamaño y del relleno. Cuéntanos para cuántas personas la quieres y qué sabor te gusta, y te decimos el precio exacto. Para encargarla necesitamos [días de antelación]. ¿Para cuándo la necesitas?
>
> **Datos que me faltan**
> - [días de antelación]
