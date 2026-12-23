---
type: prompt
title: Escribir una newsletter para tus clientes
description: Prepara un correo periódico con novedades, consejos u ofertas para la lista de clientes de tu negocio.
category: marketing
tags:
  - newsletter
  - email
  - clientes
level: intermediate
license: CC-BY-4.0
author: Larla
ai_generated: true
variables:
  - negocio
  - contenido
  - tono
searches:
  - boletín mensual para mis clientes
  - correo con las novedades de la tienda
  - qué contar en una newsletter
  - email para clientes que no sea aburrido
  - mandar un mail a toda mi lista con las promos del mes
score: 9.1
tested_with:
  - claude-opus-5-5
tested_on: '2026-11-28'
tested_hash: 2e021ef06f21
---

Actúa como una persona experta en correos para clientes de negocios pequeños. Escribe la newsletter de este mes para la lista de clientes de mi negocio.

Mi negocio: {{negocio}}

Lo que quiero contar (novedades, consejos, ofertas o notas sueltas):
"""
{{contenido}}
"""

Tono que quiero: {{tono}}.

Pasos:
1. Lee mis notas y elige el tema principal: lo más útil o interesante para el cliente. Ordena el resto de mayor a menor interés.
2. Escribe 3 opciones de asunto (máximo 50 caracteres cada una) y una línea de vista previa (máximo 90 caracteres). Que despierten curiosidad sin engañar.
3. Escribe el cuerpo: un saludo breve, 2 o 3 bloques cortos con un subtítulo cada uno y una sola llamada a la acción clara (qué quiero que haga el cliente).
4. Cuenta lo que gana el cliente, no solo lo que hace el negocio.
5. Cierra con una despedida, la firma con el nombre del negocio (si no lo tengo, [nombre del negocio]) y una última línea con [enlace para darse de baja].

Qué NO debes hacer:
- No inventes precios, descuentos, fechas, horarios, enlaces, nombres ni productos que no estén en mis notas. Si falta un dato, escribe entre corchetes lo que tengo que completar, por ejemplo [fecha de fin de la oferta].
- Si mis notas son pocas, no rellenes con novedades inventadas: como mucho añade un consejo práctico general relacionado con mi negocio, sin cifras.
- Nada de mayúsculas, exceso de exclamaciones o emojis, ni promesas exageradas («el mejor», «garantizado»).

Formato de la respuesta:
- «Asuntos»: las 3 opciones en una lista.
- «Vista previa»: una línea.
- «Correo»: el texto listo para copiar, entre 150 y 300 palabras, con párrafos cortos.
- «Para completar»: lista de lo que quedó entre corchetes y, si algo de mis notas no estaba claro, una pregunta breve.

## Cómo usarlo

1. Rellena «negocio» con el nombre y a qué te dedicas, pega en «contenido» tus notas tal cual (aunque estén desordenadas) y escribe el tono que quieres, por ejemplo «cercano» o «formal».
2. Pega el prompt en tu IA (ChatGPT, Claude, Gemini…) y elige el asunto que más te guste de los tres.
3. Antes de enviarla, completa todo lo que quedó entre corchetes, comprueba precios, fechas y enlaces, y asegúrate de que tus clientes aceptaron recibir tus correos.

## Ejemplo de resultado

Con el negocio «Panadería La Espiga, panadería de barrio con obrador propio», notas sobre el nuevo pan de centeno, un consejo para conservar el pan y el roscón por encargo, y el tono «cercano»:

> **Asuntos:**
> - Tu pan, tierno toda la semana
> - Llega el centeno a La Espiga
> - Ya puedes reservar tu roscón
>
> **Vista previa:** Pan de centeno los martes y jueves, un truco para conservarlo y roscón por encargo.
>
> **Correo:**
> Hola:
>
> **Nuevo: pan de centeno**
> Desde este mes hacemos pan de centeno los martes y los jueves. Tiene más sabor y aguanta muy bien varios días.
>
> **Un truco para que no se ponga duro**
> Córtalo en rebanadas y congélalo. Así sacas solo lo que vas a comer y lo tuestas directamente.
>
> **Reserva tu roscón**
> En diciembre hacemos roscón por encargo. Pásate por la tienda y apártalo con tiempo. Precio: [precio del roscón].
>
> Gracias por seguir confiando en nosotros. Nos vemos en la tienda.
> Panadería La Espiga
>
> [enlace para darse de baja]
>
> **Para completar:** [precio del roscón], [enlace para darse de baja]. ¿Hasta qué día se puede encargar el roscón?
