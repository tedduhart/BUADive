//! Spanish button and text box labels, so sending, paying and deleting ask for approval in apps and
//! websites that are shown in Spanish. Spoken Spanish goes to the provider like any other language.

/// Lower case without accents, so "Envía", "ENVÍA" and a decomposed "Envi\u{301}a" are the same.
fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !matches!(c, '\u{300}'..='\u{36f}'))
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            '\u{a0}' | '\u{202f}' => ' ',
            c => c,
        })
        .collect()
}

fn words(folded: &str) -> Vec<&str> {
    folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect()
}

/// Whole labels. "Ordenar" (sort), "Recargar" (reload), "Girar" (rotate) and "Cancelar" also move
/// money in some countries, but nearly every app uses them for something harmless.
const LABELS: &[&str] = &[
    "enviar", "envia", "envie", "publicar", "publique", "postear", "postea", "tuitear", "twittear", "comentar",
    "pagar", "paga", "pague", "comprar", "compre", "pedir", "transferir", "transfiere", "transfiera", "abonar",
    "depositar", "donar", "retirar", "autorizar", "apostar", "pujar",
    "eliminar", "elimina", "elimine", "borrar", "borra", "borre", "suprimir", "quitar", "remover", "desinstalar",
];

/// Labels that go on: "Enviar mensaje", "Pagar $5.000", "Eliminar para siempre".
const PREFIXES: &[&str] = &[
    "enviar ", "envia ", "envie ", "publicar ", "publique ", "postear ", "pagar ", "paga ", "pague ", "comprar ",
    "compre ", "compra ahora", "compra ya", "transferir ", "transfiere ", "transfiera ", "donar ",
    "eliminar ", "elimina ", "elimine ", "borrar ", "borra ", "borre ", "suprimir ", "desinstalar ",
    "compartir ahora", "pedir ahora", "ordenar ahora", "recargar saldo", "retirar dinero", "retirar fondos",
    "darse de baja", "darme de baja",
];

/// Layer order in drawing apps, store departments and filters. Nothing is sent, bought or lost.
const HARMLESS: &[&str] = &[
    "enviar al fondo", "enviar atras", "enviar hacia atras", "enviar detras", "comprar por ",
    "borrar filtro", "borrar formato", "borrar busqueda", "eliminar filtro", "eliminar formato",
];

/// "Confirmar la compra", "Finaliza tu pedido", "Aceptar y pagar", "Vaciar papelera": the first word
/// is harmless alone, so it only counts with what follows it.
const COMMITS: &[(&[&str], &[&str])] = &[
    (
        &[
            "confirmar", "confirma", "confirme", "finalizar", "finaliza", "finalice", "completar", "completa",
            "complete", "realizar", "realiza", "realice", "hacer", "haz", "haga", "tramitar", "tramita", "tramite",
            "efectuar", "autorizar", "autoriza", "autorice", "aprobar", "aceptar", "acepta", "acepte", "continuar",
            "proceder", "ir",
        ],
        &[
            "compra", "pedido", "orden", "pago", "transferencia", "giro", "deposito", "retiro", "envio", "donacion",
            "eliminacion", "pagar", "comprar", "enviar", "transferir", "publicar", "eliminar", "borrar",
        ],
    ),
    (&["vaciar", "vacia", "vacie"], &["papelera", "basura", "cuenta"]),
    (&["cerrar", "cancelar"], &["cuenta", "suscripcion"]),
];

/// Words between the two halves of a commit: "Proceder al pago", "Realiza tu pedido".
const LINKS: &[&str] = &[
    "a", "al", "con", "de", "el", "ella", "en", "la", "las", "los", "mi", "mis", "su", "sus", "tu", "tus", "un",
    "una", "y",
];

/// Whether a control with this label sends, publishes, buys, pays or deletes something.
pub fn is_consequential_label(label: &str) -> bool {
    let low = fold(label);
    // "Eliminar…", "🗑 Eliminar" and "¡Comprar ahora!"
    let low = low.trim_matches(|c: char| !c.is_alphanumeric());
    if HARMLESS.iter().any(|p| low.starts_with(p)) {
        return false;
    }
    if LABELS.contains(&low) || PREFIXES.iter().any(|p| low.starts_with(p)) {
        return true;
    }
    let words = words(low);
    let Some((verb, rest)) = words.split_first() else {
        return false;
    };
    let Some(object) = rest.iter().find(|w| !LINKS.contains(w)) else {
        return false;
    };
    COMMITS.iter().any(|(verbs, objects)| verbs.contains(verb) && objects.contains(object))
}

/// Whether Enter in a text box with this label sends a message, comment or post.
pub fn is_message_field(label: &str) -> bool {
    let low = fold(label);
    !is_search_field(label)
        && (words(&low).iter().any(|w| {
            ["mensaje", "comentario", "responder", "respuesta"].iter().any(|p| w.starts_with(p)) || *w == "responde"
        }) || ["que esta pasando", "que estas pensando", "que hay de nuevo", "que novedades"]
            .iter()
            .any(|p| low.contains(p)))
}

pub fn is_search_field(label: &str) -> bool {
    words(&fold(label)).iter().any(|w| ["buscar", "busca", "buscador", "busque", "busqueda"].contains(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_that_send_pay_or_delete_need_approval() {
        for label in [
            "Enviar", "ENVIAR", "Envía", "Envi\u{301}a", "Enviá", "Enviar mensaje", "Enviar todo", "Publicar",
            "Publicar ahora", "Postear", "Comentar", "Pagar", "Pagar $5.000", "Pagar\u{a0}ahora", "Pagar con Webpay",
            "Comprar", "Comprar ahora", "¡Compra ahora!", "Transferir", "Donar", "Recargar saldo",
            "Eliminar", "Eliminar…", "🗑 Eliminar", "ELIMINAR PARA SIEMPRE", "Eliminar definitivamente", "Borrar",
            "Borrar historial", "Suprimir", "Quitar", "Desinstalar", "Darse de baja",
        ] {
            assert!(is_consequential_label(label), "{label}");
        }
    }

    #[test]
    fn a_harmless_verb_needs_approval_with_what_it_commits_to() {
        for label in [
            "Confirmar compra", "Confirmar la compra", "Confirma tu pedido", "Finalizar compra", "Finaliza tu compra",
            "Realizar pedido", "Realiza tu pedido y paga", "Hacer pedido", "Tramitar pedido", "Proceder al pago",
            "Continuar con el pago", "Ir a pagar", "Aceptar y pagar", "Confirmar y enviar", "Confirmar transferencia",
            "Confirmar eliminación", "Autorizar pago", "Vaciar papelera", "Vaciar la papelera", "Cerrar mi cuenta",
            "Cancelar suscripción", "Cancelar mi suscripción",
        ] {
            assert!(is_consequential_label(label), "{label}");
        }
    }

    #[test]
    fn ordinary_labels_do_not_ask() {
        for label in [
            "", "…", "Cancelar", "Cerrar", "Cerrar sesión", "Cerrar ventana", "Guardar", "Aceptar", "Confirmar",
            "Continuar", "Continuar con Google", "Finalizar", "Hacer clic", "Ir a inicio", "Abrir", "Enviados",
            "Envíos", "Elementos eliminados", "Pagos", "Métodos de pago", "Página siguiente", "Mis compras",
            "Mis pedidos", "Carrito", "Compra protegida", "Comprar por categoría", "Publicaciones", "Pública",
            "Pública en la web", "Comentarios", "Responder", "Ordenar", "Ordenar por fecha", "Recargar", "Girar",
            "Enviar al fondo", "Enviar atrás", "Enviar hacia atrás", "Borrar filtros", "Borrar búsqueda", "Papelera",
        ] {
            assert!(!is_consequential_label(label), "{label}");
        }
    }

    #[test]
    fn message_boxes_are_told_from_search_boxes() {
        for label in [
            "Escribe un mensaje", "Mensaje", "Mensajes a Ana", "Agrega un comentario…", "Añadir un comentario",
            "Responder a Ana", "Postea tu respuesta", "¿Qué está pasando?", "¿Qué estás pensando?",
        ] {
            assert!(is_message_field(label), "{label}");
        }
        for label in [
            "Buscar", "Buscar mensajes", "Busca en los comentarios", "Búsqueda de mensajes", "Título", "Correo",
            "Correspondencia", "Nombre", "",
        ] {
            assert!(!is_message_field(label), "{label}");
        }
    }
}
