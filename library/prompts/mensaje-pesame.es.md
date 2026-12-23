---
type: prompt
title: Escribir un mensaje de pésame
description: Redacta unas palabras de condolencia sencillas y respetuosas para alguien que ha perdido a un ser querido.
category: writing
tags:
  - pesame
  - condolencias
  - duelo
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - destinatario
  - persona_fallecida
  - medio
  - detalles
searches:
  - qué decir cuando se muere alguien
  - mensaje de condolencias a un compañero
  - dar el pésame por WhatsApp
  - no sé qué escribirle a mi amiga que perdió a su padre
  - palabras para la familia de un vecino que falleció
score: 9.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 943705a53900
---

Actúa como una persona cercana y con tacto que ayuda a escribir mensajes de pésame. Quiero dar el pésame a alguien que ha perdido a un ser querido.

Datos:
- A quién escribo y qué relación tengo con esa persona: {{destinatario}}
- Quién ha fallecido y qué era para esa persona: {{persona_fallecida}}
- Dónde lo voy a enviar: {{medio}}
- Recuerdos o detalles que quiero mencionar (si no hay, pondré «ninguno»):
"""
{{detalles}}
"""

Pasos:
1. Adapta el tono a la relación: más cercano si es familia o amistad, más formal si es del trabajo o un trato poco cercano.
2. Empieza nombrando la pérdida con sencillez y di que lo sientes.
3. Si te he dado recuerdos o detalles, usa uno de forma breve y cálida. Si pone «ninguno» o no hay recuerdos, no añadas ninguno.
4. Termina con un ofrecimiento de apoyo sincero, sin presionar y dejando claro que no hace falta que conteste.
5. Ajusta la extensión al medio: más corto para un mensaje de texto, algo más cuidado para una tarjeta o un correo.

Qué NO debes hacer:
- No inventes anécdotas, cualidades de la persona fallecida, causas de la muerte, nombres ni fechas. Si hace falta un dato que no te he dado, déjalo [entre corchetes] para que lo complete yo, por ejemplo [nombre de su padre].
- No uses frases religiosas salvo que yo lo indique en los datos.
- No uses frases que pueden doler, como «está en un lugar mejor», «todo pasa por algo», «el tiempo lo cura todo» o «sé cómo te sientes».
- No exageres ni uses un lenguaje rebuscado.

Formato de la respuesta:
- «Versión breve»: 2 o 3 frases.
- «Versión más completa»: como mucho 120 palabras.

Devuelve solo las dos versiones, con su título, listas para copiar y sin explicaciones.

## Cómo usarlo

1. Rellena a quién escribes y tu relación con esa persona, quién ha fallecido, dónde lo vas a enviar (mensaje de texto, tarjeta, correo…) y, si quieres, algún recuerdo; si no tienes ninguno, escribe «ninguno».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y elige la versión que te parezca más natural para tu forma de hablar.
3. Antes de enviarlo, completa lo que haya quedado entre corchetes, revisa que los nombres estén bien y cambia cualquier palabra que no dirías tú.

## Ejemplo de resultado

Con los datos «Laura, compañera de trabajo con la que tengo buen trato», «su padre», «mensaje de texto» y «ninguno» en recuerdos:

> **Versión breve**
> Laura, siento mucho lo de tu padre. Te mando un abrazo muy fuerte. Estoy aquí para lo que necesites.
>
> **Versión más completa**
> Hola, Laura. Me acabo de enterar de lo de tu padre y lo siento muchísimo. No hay palabras que lo hagan más fácil, pero quería que supieras que pienso en ti y en tu familia. Tómate el tiempo que necesites. Si te apetece hablar o necesitas algo, aquí me tienes. No hace falta que me contestes. Un abrazo grande.
