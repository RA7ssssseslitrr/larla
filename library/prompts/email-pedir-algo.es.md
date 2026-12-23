---
type: prompt
title: Escribir un email para pedir algo
description: Redacta un correo claro y educado para pedir información, un favor, un permiso o un documento.
category: work
tags:
  - email
  - pedir
  - trabajo
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - destinatario
  - peticion
  - tono
searches:
  - correo para pedirle algo a mi jefe
  - cómo pedir un favor por email sin molestar
  - email pidiendo un certificado a recursos humanos
  - pedir información a un proveedor
  - solicitar por mail una constancia a la empresa
score: 9.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 8321889bbfe1
---

Actúa como una persona experta en comunicación profesional. Escribe un correo electrónico para pedir algo de forma clara y educada.

A quién va dirigido: {{destinatario}}

Qué necesito pedir y los detalles que tengo:
"""
{{peticion}}
"""

Tono que quiero: {{tono}}.

Cómo tiene que ser el correo:
1. Escribe un asunto corto que diga de qué va la petición.
2. Saluda de forma adecuada a la persona destinataria y explica el motivo del correo en una o dos frases.
3. Di qué pides de forma directa y concreta, en las primeras líneas, sin rodeos ni disculpas excesivas.
4. Si ayuda, explica brevemente para qué lo necesitas. Pon fácil la respuesta: deja claro qué tiene que hacer la otra persona y para cuándo, solo si yo lo he indicado.
5. Cierra con un agradecimiento breve y una despedida.

Qué NO debes hacer:
- No inventes fechas, plazos, nombres, cifras, números de referencia ni motivos que no aparezcan en mis datos. Si hace falta alguno, escribe entre corchetes lo que tengo que completar yo, por ejemplo [fecha] o [tu nombre].
- No presiones, no suenes exigente y no uses frases hechas de plantilla.
- No añadas promesas ni compromisos en mi nombre que yo no haya mencionado.

Formato de la respuesta:
- Primera línea: «Asunto: …».
- Después, el cuerpo del correo: como mucho 150 palabras, con frases cortas y párrafos breves.
- Si mis datos son confusos o falta algo importante, al final y separado del correo añade «Para revisar:» con una lista de como mucho tres puntos sobre lo que conviene completar o aclarar.

Devuelve solo eso, listo para copiar.

## Cómo usarlo

1. Rellena a quién va el correo (por ejemplo «mi jefa, Laura» o «el departamento de recursos humanos»), qué necesitas pedir con los detalles que tengas y el tono que quieres, como «formal» o «cercano».
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y envíalo.
3. Antes de mandar el correo, completa todo lo que haya quedado entre corchetes, revisa la lista «Para revisar» si aparece y comprueba que las fechas y los nombres son correctos.

## Ejemplo de resultado

Con el destinatario «mi jefa, Laura», la petición «Quiero pedir el viernes 12 libre porque tengo una mudanza. Tengo el trabajo al día» y el tono «cercano pero profesional»:

> Asunto: Petición de día libre el viernes 12
>
> Hola, Laura:
>
> Te escribo para pedirte el viernes 12 libre. Ese día tengo una mudanza y necesito la jornada completa para organizarla.
>
> Tengo el trabajo al día, así que no debería afectar a lo que tenemos en marcha.
>
> ¿Me dices si te parece bien?
>
> Gracias, Laura.
>
> Un saludo,
> [tu nombre]
