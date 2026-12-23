---
type: prompt
title: Convertir notas sueltas en un texto ordenado
description: Toma tus apuntes, ideas o frases sueltas y los convierte en un texto con orden y sentido.
category: writing
tags:
  - ordenar-ideas
  - notas
  - redactar
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - notas
  - tipo_de_texto
  - para_quien
searches:
  - tengo las ideas pero no sé ordenarlas
  - pasar mis apuntes a limpio
  - convertir notas del móvil en un texto
  - escribir algo a partir de una lista de puntos
  - lo apunté todo en el celular y es un lío
score: 8.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: dddc984a6a59
---

Actúa como una persona que redacta con claridad y sabe ordenar ideas. Te paso mis notas tal como las apunté: frases sueltas, abreviaturas, ideas repetidas o desordenadas. Conviértelas en un texto ordenado y con sentido.

Mis notas:
"""
{{notas}}
"""

Qué quiero obtener: {{tipo_de_texto}}
Para quién es: {{para_quien}}

Pasos:
1. Lee todas las notas y agrupa las ideas que hablan de lo mismo. Si algo se repite, inclúyelo una sola vez.
2. Elige un orden lógico (de lo general a lo concreto, por fechas o por importancia) y escribe el texto en ese orden, con frases completas y palabras que unan unas ideas con otras.
3. Desarrolla las abreviaturas solo si su significado está claro. Si una nota no se entiende, no la adivines: márcala así: [nota poco clara: «…»].
4. Adapta el tono y la forma al tipo de texto y a quién lo va a leer.

Qué NO debes hacer:
- No añadas ideas, datos, cifras, fechas, nombres ni conclusiones que no estén en mis notas. Si el texto necesita un dato que falta, escribe entre corchetes lo que tengo que completar, por ejemplo [fecha de la reunión].
- No cambies el sentido de lo que apunté.
- No uses frases de relleno ni introducciones genéricas.

Formato de la respuesta:
- Primero, el texto terminado y listo para copiar. Párrafos cortos; usa subtítulos o viñetas solo si el tipo de texto lo pide. Extensión proporcional a las notas, como mucho 400 palabras.
- Después, bajo el título «Para revisar», una lista breve con: lo que quedó entre corchetes, las notas que no usaste y por qué, y como mucho dos preguntas si algo era ambiguo. Si no hay nada pendiente, escribe «Nada pendiente».

## Cómo usarlo

1. Pega tus notas tal cual en «notas» (no hace falta limpiarlas), escribe en «tipo de texto» qué quieres obtener (un correo, un resumen, una publicación, un discurso…) y en «para quién» quién lo va a leer.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Lee la sección «Para revisar»: completa lo que quedó entre corchetes, responde a las dudas si las hay y comprueba que el texto dice lo que tú querías decir antes de usarlo.

## Ejemplo de resultado

Con unas notas de reunión («cambiar proveedor cajas?? / Marta ve presupuestos / entregas tarde x 3a vez / reunión otra vez semana q viene»), el tipo de texto «correo al equipo» y para quién «mis compañeros del almacén»:

> Hola, equipo:
>
> Les resumo lo que hablamos en la reunión. El proveedor de cajas ha entregado tarde por tercera vez, así que estamos valorando cambiarlo. Marta se encarga de pedir presupuestos a otros proveedores.
>
> Volveremos a reunirnos la semana que viene, el [día y hora].
>
> **Para revisar**
> - Completa el día y la hora de la próxima reunión.
> - ¿El cambio de proveedor ya está decidido o solo se está valorando? Lo he escrito como «valorando».
