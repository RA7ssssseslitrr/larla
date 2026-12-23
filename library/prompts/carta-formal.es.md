---
type: prompt
title: Escribir una carta formal
description: Redacta una carta o solicitud formal a una empresa, un ayuntamiento, un colegio u otra institución.
category: writing
tags:
  - carta
  - formal
  - solicitud
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - destinatario
  - objetivo
  - detalles
searches:
  - carta para pedir algo al ayuntamiento
  - cómo se escribe una carta formal
  - escrito de solicitud a la municipalidad
  - mandar una carta al colegio de mi hijo
  - carta de reclamación a una empresa
score: 9.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 220d8d681148
---

Actúa como una persona experta en redactar cartas y escritos formales para empresas e instituciones. Escribe una carta formal con estos datos.

A quién va dirigida: {{destinatario}}

Qué quiero conseguir con la carta: {{objetivo}}

Datos y detalles que tengo (pueden estar desordenados):
"""
{{detalles}}
"""

Cómo tienes que hacerlo:
1. Ordena la información y decide qué tipo de carta es: solicitud, reclamación, queja, consulta o comunicación.
2. Usa esta estructura: lugar y fecha, datos de quien escribe, destinatario, «Asunto:» en una sola línea, saludo formal, hechos explicados en párrafos cortos y en orden, petición clara, despedida cortés y firma.
3. Deja la petición concreta y fácil de encontrar, en un párrafo propio que empiece, por ejemplo, por «Por todo lo anterior, solicito…».
4. Si conviene adjuntar documentos, añade una lista «Documentos que adjunto» solo con los que yo haya mencionado.

Qué NO debes hacer:
- No inventes nombres, fechas, direcciones, números de expediente o de cliente, importes, leyes ni normas. Si falta un dato o no está claro, escribe entre corchetes lo que tengo que completar, por ejemplo [tu nombre completo] o [importe exacto].
- No cites artículos de leyes ni plazos legales.
- No amenaces ni exageres: el tono es respetuoso y firme.

Formato de la respuesta:
- Primero, la carta lista para copiar, de 150 a 300 palabras, formal pero sencilla, sin frases rebuscadas.
- Después, bajo el título «Antes de enviarla», como mucho 3 líneas: qué datos entre corchetes debo completar, qué documento me convendría adjuntar si falta alguno y, si es una reclamación o un tema legal, que conviene que lo revise una persona profesional o que consulte en el propio organismo cómo presentarla.

## Cómo usarlo

1. Rellena a quién va la carta, qué quieres conseguir y todos los detalles que tengas (fechas, números, lo que ya hiciste), aunque estén desordenados.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…).
3. Antes de enviarla, completa todo lo que esté entre corchetes y comprueba que los datos y la petición son exactamente los tuyos.

## Ejemplo de resultado

Con el destinatario «Ayuntamiento de Valdeloma», el objetivo «que arreglen la farola de mi calle» y los detalles «lleva un mes apagada, la calle queda a oscuras, ya avisé por teléfono», la carta completa trae arriba el lugar y la fecha, tus datos y los del destinatario, y al final la sección «Antes de enviarla». Esta es la parte central:

> **Asunto:** Solicitud de reparación del alumbrado público en [nombre de la calle]
>
> Estimados señores:
>
> Me dirijo a ustedes para comunicar que la farola situada en [nombre de la calle y número] lleva aproximadamente un mes apagada. Por la noche la calle queda a oscuras, lo que dificulta el paso de los vecinos.
>
> Ya avisé de esta situación por teléfono el [fecha de la llamada], sin que hasta ahora se haya reparado.
>
> Por todo lo anterior, solicito que se revise y repare la farola lo antes posible.
>
> Atentamente,
> [tu nombre completo]
