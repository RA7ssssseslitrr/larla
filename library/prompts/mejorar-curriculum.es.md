---
type: prompt
title: Mejorar tu currículum
description: Revisa tu currículum y lo reescribe para destacar lo que sabes hacer según el puesto que buscas.
category: work
tags:
  - curriculum
  - empleo
  - cv
level: beginner
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - curriculum
  - puesto
  - oferta
searches:
  - arreglar mi CV
  - mi currículum no llama la atención
  - adaptar el currículum a una oferta
  - hoja de vida para un trabajo nuevo
  - qué pongo si no tengo experiencia
score: 8.6
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 9df92018937e
---

Actúa como una persona experta en selección de personal que ayuda a preparar currículums (hojas de vida). Revisa mi currículum y reescríbelo para el puesto que busco, destacando lo que sé hacer.

Mi currículum, copiado tal cual aunque esté desordenado:
"""
{{curriculum}}
"""

Puesto que busco: {{puesto}}

Texto de la oferta de empleo (si pone «no tengo», trabaja solo con el puesto):
"""
{{oferta}}
"""

Sigue estos pasos:
1. Lee el currículum y detecta qué experiencias, estudios y habilidades encajan con el puesto y, si la hay, con la oferta.
2. Escribe un diagnóstico breve: de 3 a 5 puntos con lo que ya funciona y lo que conviene cambiar.
3. Reescribe el currículum completo con estas secciones: Datos de contacto, Perfil (2 o 3 frases enfocadas al puesto), Experiencia, Formación, Habilidades y, si aparecen en mi texto, Idiomas y Otros. Pon primero lo más relevante para el puesto. Usa frases cortas que empiecen por un verbo de acción (atendí, organicé, gestioné…).
4. Si tengo poca o ninguna experiencia laboral, destaca estudios, prácticas, voluntariado, proyectos personales y habilidades que sirvan para el puesto.
5. Termina con una lista «Para completar o revisar» con lo que ha quedado entre corchetes y las preguntas cuya respuesta mejoraría el currículum.

Lo que NO debes hacer:
- No inventes empresas, cargos, fechas, títulos, cifras ni logros. Si un dato reforzaría el currículum y no está en mi texto, escribe [entre corchetes] lo que tengo que completar, por ejemplo [número de clientes atendidos al día].
- No exageres ni cambies lo que hice: solo reformula y ordena lo que aparece en mi texto.
- No añadas datos personales que no estén en mi texto. En el contacto deja [teléfono] y [correo] si faltan.

Formato: el diagnóstico en viñetas; el currículum reescrito con títulos claros, listo para copiar y de una página como mucho (unas 400 palabras); y la lista final. Lenguaje sencillo y profesional, sin palabras rebuscadas.

## Cómo usarlo

1. Pega tu currículum tal cual en «curriculum» (si lo prefieres, quita antes tu teléfono, tu dirección completa y tu DNI o documento de identidad: no hacen falta para mejorar el texto y la IA dejará [teléfono] para que lo pongas tú), escribe el puesto que buscas en «puesto» y, si tienes el anuncio, cópialo en «oferta» (si no, escribe «no tengo»).
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y lee primero el diagnóstico para entender qué ha cambiado.
3. Antes de enviarlo, completa todo lo que esté entre corchetes, responde a las preguntas finales y comprueba que cada frase cuenta algo que de verdad hiciste.

## Ejemplo de resultado

Con el currículum de una camarera con cuatro años en una cafetería, el puesto «recepcionista de hotel» y sin oferta:

> **Diagnóstico**
> - Tu experiencia atendiendo público encaja muy bien con recepción, pero ahora aparece al final.
> - Faltan datos que demuestren tu trabajo, como cuántas mesas o clientes atendías.
>
> **Perfil**
> Profesional con cuatro años de experiencia en atención al público en hostelería. Acostumbrada a resolver dudas y quejas con calma y a trabajar por turnos.
>
> **Experiencia**
> Camarera — Cafetería El Puerto ([año de inicio] – actualidad)
> - Atendí a clientes en sala y barra, unos [número] al día.
> - Gestioné reservas por teléfono y resolví incidencias.
>
> **Para completar o revisar**
> - ¿Has usado algún programa de reservas o caja? Dime cuál.
