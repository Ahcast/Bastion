#let d = json("data.json")
#let money(value) = "L " + value
#let title = if d.kind == "delivery" { "Nota de entrega" } else if d.kind == "receipt" { "Recibo de Pago" } else if not d.issued { "Factura Proforma" } else { "Factura" }
#set document(title: title + " " + d.number, author: d.company.name)
#set page(paper: "us-letter", margin: 0.5in, numbering: if d.kind == "receipt" { none } else { "1 / 1" })
#set text(font: ("Arial", "Liberation Sans", "Libertinus Serif"), size: 9pt, lang: "es")
#if d.kind == "receipt" {
 let muted = rgb("#65727e")
 let border = rgb("#d0d5d9")
 let wrap(value) = value.split(" ").map(part => if part.len() <= 35 { part } else { part.clusters().join("\u{200b}") }).join(" ")
 grid(columns:(130pt,1fr),gutter:12pt,
  if d.logo { image("logo.png",width:125pt,height:58pt,fit:"contain") } else { text(size:15pt,weight:"bold",wrap(d.company.name)) },
  [#strong[RTN:] #wrap(d.company.rtn) \ #strong[Correo:] #wrap(d.company.email) \ #strong[Teléfono:] #wrap(d.company.phone) \ #strong[Dirección:] #wrap(d.company.address)])
 v(10pt)
 line(length:100%,stroke:0.5pt + border)
 v(18pt)
 grid(columns:(1fr,180pt),gutter:20pt,
  [#text(size:18pt,weight:"bold",title) \ #v(6pt) Emitido a #strong(wrap(d.client_name)) \ Por concepto de Factura #strong(d.number)],
  [#grid(columns:(1fr,auto),gutter:5pt,align:(left,right),
    text(fill:muted)[Fecha],strong(d.date),
    text(fill:muted)[Total],strong(money(d.totals.total)))])
 v(18pt)
 line(length:100%,stroke:0.5pt + border)
 v(16pt)
 set par(justify:true)
 [Hemos recibido de #wrap(d.client_name) la cantidad de #strong(money(d.totals.total)) por concepto de pago de la Factura #d.number.]
 v(12pt)
 [#strong[Total en letras:] #upper(d.total_words)]
 v(20pt)
 line(length:100%,stroke:0.5pt + border)
 v(1fr)
 grid(columns:(1fr,1fr),gutter:70pt,
  [#text(size:8pt,weight:"bold",fill:muted)[FIRMA AUTORIZADA] \ #v(10pt) #line(length:120pt,stroke:0.7pt)],
  [#text(size:8pt,weight:"bold",fill:muted)[FECHA] \ #v(10pt) #line(length:120pt,stroke:0.7pt)])
} else { [
#let compact(value) = value.replace(regex("\s+"), " ").trim()
#let wrap(value) = compact(value).split(" ").map(part => if part.len() <= 35 { part } else { part.clusters().join("\u{200b}") }).join(" ")
#let display(value) = if compact(value) == "" { "—" } else { wrap(value) }
#set par(leading:2pt,spacing:4pt)
#line(length:100%,stroke:1pt)
#let company = text(size:8.5pt)[#strong(wrap(d.company.name)) · #strong[RTN:] #wrap(d.company.rtn) · #wrap(d.company.address) · #wrap(d.company.phone) · #wrap(d.company.email)]
#if d.logo {
 grid(columns:(112pt,1fr),gutter:12pt,align:horizon,
  image("logo.png",width:108pt,height:40pt,fit:"contain"),company)
} else { company }
#v(4pt)
#grid(columns:(1fr,auto,auto),gutter:18pt,align:horizon,
 text(size:15pt,weight:"bold",title),
 [#strong[Número:] #wrap(d.number)],
 [#strong[Fecha:] #d.date])
#v(4pt)
#block(width:100%,inset:(x:6pt,y:5pt),stroke:0.5pt + rgb("#b6bcc2"))[
 #grid(columns:(1fr,150pt),gutter:12pt,align:(left,right),
  [#strong[Cliente:] #wrap(d.client_name)],
  [#strong[RTN:] #wrap(d.client_rtn)])
]
#v(6pt)
#set table(inset:(x:5pt,y:4pt),stroke:(bottom:0.4pt),align:(right,left,right,right,right))
#if d.kind == "delivery" {
 table(columns:(auto,1fr),align:(right,left),table.header(repeat:true,..("Cantidad","Descripción").map(x=>text(size:8pt,weight:"bold",x))),..d.items.map(i=>(i.quantity,i.description)).flatten())
} else {
 table(columns:(auto,1fr,auto,auto,auto),table.header(repeat:true,..("Cantidad","Descripción","Precio unitario","Descuento","Importe").map(x=>text(size:8pt,weight:"bold",x))),..d.items.map(i=>(i.quantity,i.description,money(i.unit_price),money(i.discount),money(i.total))).flatten())
}
#v(8pt)
#if d.kind != "delivery" {
 let term = if d.payment_term_type == "credito" { "Crédito (" + str(d.credit_days) + " días)" } else { "Contado" }
 let discount_type = if d.discount_type == "percent" { "Porcentaje" } else { "Valor (HNL)" }
 let discount = if d.discount_type == "percent" { d.discount_value + "%" } else { money(d.discount_value) }
 let label(value) = text(size:8pt,weight:"bold",value)
 block(width:100%,breakable:false)[
 #grid(columns:(1fr,265pt),gutter:18pt,align:top,
 table(columns:(140pt,1fr),stroke:none,inset:(x:0pt,y:2pt),align:(left,right),
 label("Términos"),term,
 label("Descuento"),discount_type,
 label("Valor descuento"),discount,
 label("Referencia"),display(d.order_number),
 label("Orden de Compra / Exenta No."),display(d.purchase_order_exempt_number),
 label("Constancia de Registro No."),display(d.registration_certificate_number),
 label("Registro SAG No."),display(d.sag_registration_number)),
 table(columns:(1fr,auto),stroke:none,inset:2pt,align:(left,right),
 [Subtotal],money(d.totals.subtotal),
 [Importe exonerado],money(d.totals.importe_exonerado),
 [Importe exento],money(d.totals.importe_exento),
 [Importe gravado 15%],money(d.totals.importe_gravado_15),
 [Importe gravado 18%],money(d.totals.importe_gravado_18),
 [Descuentos y rebajas],money(d.totals.descuentos_rebajas),
 [ISV 15%],money(d.totals.isv_15),[ISV 18%],money(d.totals.isv_18),
 strong("Total de factura"),strong(money(d.totals.total)),
 [Total pagado],money(d.paid_total),[Saldo],money(d.balance)))
 ]
} else {
 [#strong[Referencia:] #display(d.order_number)]
}
#if d.public_notes != "" { [#v(6pt) #strong[Notas:] \ #d.public_notes] }
#if d.sar != none and d.kind == "invoice" {
 block(width:100%,breakable:false)[#v(6pt) #line(length:100%,stroke:0.5pt) \ #text(size:8pt)[#d.sar.sar_text · #strong[Rango autorizado:] #d.sar.limit_range · #strong[Fecha límite de emisión:] #d.sar.limit_date]]
}
]
}
