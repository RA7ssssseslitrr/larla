---
type: prompt
title: Preparar un discurso para una celebración
description: Escribe un discurso breve para una boda, un cumpleaños, una jubilación o una graduación, con tu estilo.
category: writing
tags:
  - discurso
  - boda
  - celebracion
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - ocasion
  - quien_habla
  - estilo_y_duracion
  - anecdotas
searches:
  - discurso de padrino de boda
  - unas palabras para la jubilación de un compañero
  - tengo que hablar en la fiesta y no sé qué decir
  - brindis para los 50 de mi padre
  - discurso de graduación corto
score: 8.7
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: cf7cd39bc5a5
---

Actúa como una persona que escribe discursos para celebraciones y sabe que se van a decir en voz alta, delante de gente. Escribe un discurso con los datos que te doy.

Ocasión y persona o personas homenajeadas: {{ocasion}}
Quién va a hablar y qué relación tiene con ellas: {{quien_habla}}
Estilo y duración que quiero: {{estilo_y_duracion}}

Anécdotas, rasgos y datos que quiero usar:
"""
{{anecdotas}}
"""

Cómo hacerlo:
1. Empieza con una frase breve que diga quién habla y enganche al público.
2. Elige solo las 2 o 3 anécdotas o rasgos con más fuerza y cuéntalos con los detalles que te he dado. El resto déjalo fuera o, como mucho, menciónalo en media frase. Si un dato viene con dudas (por ejemplo, con interrogaciones), no lo uses y pregúntalo al final.
3. Mezcla humor y emoción según el estilo pedido. El humor siempre cariñoso: nada que avergüence a nadie, ni exparejas, ni dinero, ni temas delicados.
4. Termina con un deseo o un brindis claro y propio de esta persona que invite a levantar la copa o a aplaudir.
5. Extensión: unas 130 palabras por minuto. «Brindis corto»: entre 60 y 100 palabras. «Corto» o «no muy largo»: entre 180 y 250. Si no indico duración: unas 260. Cuenta las palabras antes de entregarlo y ajústalo.
6. Escribe para leer en voz alta: frases cortas, sin construcciones enrevesadas. Marca con (pausa) los momentos para respirar o esperar risas. Relee cada frase como si la dijeras tú.

Qué NO hacer:
- No inventes anécdotas, nombres, fechas, lugares ni cifras. Tampoco adornes con detalles de escena que no te he dado: horas del día, dónde se celebra, quién está en la sala, cuánto dura algo o cómo reaccionaron otras personas. Si hace falta un dato, deja entre corchetes lo que tengo que completar, por ejemplo [nombre de la novia].
- No uses citas famosas ni frases de tarjeta como «te lo has ganado», «te vamos a echar de menos», «por muchos años más», «hoy es un día muy especial» o «lo mejor está por llegar», salvo que yo te lo pida.

Formato de salida: el discurso listo para leer, en párrafos cortos y sin título. Debajo, una línea «Para completar:» con todo lo que haya quedado entre corchetes (o «nada» si no hay) y, como mucho, 2 preguntas sobre datos que lo harían más personal.

## Cómo usarlo

1. Rellena la ocasión y a quién se homenajea, quién habla y su relación, el estilo y la duración (por ejemplo «emotivo, 2 minutos» o «brindis corto») y pega tus anécdotas tal cual, aunque estén desordenadas.
2. Pega el prompt completo en tu IA (ChatGPT, Claude, Gemini…) y pide cambios si quieres otro tono o más brevedad.
3. Completa lo que haya quedado entre corchetes, comprueba que todo lo que cuenta es verdad y léelo en voz alta una vez cronometrándote antes del día.

## Ejemplo de resultado

Con la jubilación de Rosa, enfermera del turno de noche, contada por su compañera Marta en tono emotivo y sencillo, 2 minutos:

> Soy Marta. Llevo doce años compartiendo turno de noche con Rosa. Y hoy me toca a mí hablar, cuando la que sabía calmar a todo el mundo era ella. (pausa)
>
> Cuando llegué nueva, no sabía casi nada. Rosa me lo enseñó casi todo. Con paciencia. Sin hacerme sentir torpe ni una vez. (pausa)
>
> Y luego estaba su manera de tranquilizar a los pacientes nerviosos: les cantaba bajito. Ni medicinas ni prisas. Su voz. (pausa)
>
> …Rosa, levanto mi vaso por ti: por todo lo que nos enseñaste y por las canciones que ahora vas a cantar en casa. ¡Por Rosa!
>
> Para completar: [tipo de bizcocho de los viernes]. ¿Recuerdas alguna canción que cantara a menudo?
