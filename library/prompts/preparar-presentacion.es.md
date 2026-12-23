---
type: prompt
title: Preparar una presentación
description: Organiza el contenido de una presentación diapositiva a diapositiva y te propone qué decir en cada una.
category: work
tags:
  - presentacion
  - diapositivas
  - hablar-en-publico
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - tema_y_objetivo
  - publico
  - duracion
  - notas
searches:
  - hacer un PowerPoint para el lunes
  - qué pongo en cada diapositiva
  - guion para presentar un proyecto
  - tengo que exponer delante de la empresa
  - presentación en PowerPoint o Google Slides
score: 8.9
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 683fdccbc0c8
---

Actúa como una persona experta en preparar presentaciones de trabajo claras y fáciles de seguir. Ayúdame a organizar mi presentación diapositiva a diapositiva y a saber qué decir en cada una.

De qué trata y qué quiero conseguir: {{tema_y_objetivo}}
Quién me va a escuchar: {{publico}}
Tiempo que tengo: {{duracion}}

Mis notas y datos (pueden estar desordenados):
"""
{{notas}}
"""

Pasos:
1. Empieza con una frase que diga cuántas diapositivas propones y por qué. Como referencia, una diapositiva por cada 1 o 2 minutos.
2. Ordena el contenido así: un inicio que enganche y diga para qué sirve la presentación, un desarrollo con las ideas principales y un cierre con lo que quiero que el público recuerde o haga.
3. Para cada diapositiva escribe:
   - Número y título corto.
   - En pantalla: como mucho 3 o 4 puntos breves, o una idea visual (gráfico, foto, tabla).
   - Qué decir: de 2 a 4 frases en lenguaje hablado, en primera persona, como si yo las dijera.
   - Tiempo aproximado.
4. Adapta el vocabulario y el nivel de detalle a quien me escucha.
5. Termina con 3 consejos breves para presentar este contenido y una lista de «Pendiente de completar».

Qué NO debes hacer:
- No inventes cifras, fechas, nombres, resultados, porcentajes ni citas que no estén en mis notas. Si una diapositiva necesita un dato que no tengo, escribe [dato que falta: …] y añádelo a la lista de pendientes.
- No llenes la pantalla de texto: lo largo va en «Qué decir».
- No añadas temas que no tengan que ver con mi objetivo.

Formato: un bloque por diapositiva con su título en negrita, sin introducciones largas. Máximo unas 700 palabras en total.

Si mis notas son escasas o el objetivo no está claro, haz igualmente la mejor propuesta posible con lo que hay y, al final, hazme como mucho 3 preguntas para mejorarla.

## Cómo usarlo

1. Rellena de qué trata la presentación y qué quieres conseguir, quién te escucha y cuánto tiempo tienes; en «notas» pega todo lo que tengas, aunque esté desordenado.
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y pasa el resultado a PowerPoint, Google Slides o el programa que uses.
3. Antes de presentar, completa todo lo que esté [entre corchetes], comprueba que cada dato es correcto y ensaya en voz alta para ajustar los tiempos.

## Ejemplo de resultado

Con el tema «presentar los resultados del nuevo sistema de pedidos para que dirección apruebe ampliarlo», el público «el equipo de dirección», 10 minutos y unas notas sueltas sobre el piloto:

> Propongo 6 diapositivas: a unos 80 segundos cada una son unos 8 minutos, y quedan 2 para preguntas.
>
> **Diapositiva 1. Menos errores, pedidos más rápidos**
> - En pantalla: el título y una foto del almacén.
> - Qué decir: «Hace tres meses probamos un sistema nuevo de pedidos en una sola tienda. Hoy les cuento qué ha pasado y por qué creo que vale la pena ampliarlo».
> - Tiempo: 1 minuto.
>
> **Diapositiva 3. Lo que ha cambiado**
> - En pantalla: gráfico de errores antes y después ([dato que falta: número de errores al mes antes del piloto]).
> - Qué decir: «Los errores en los pedidos han bajado de forma clara…»
