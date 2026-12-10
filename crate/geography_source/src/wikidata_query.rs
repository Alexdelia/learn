pub(crate) const QUERY: &str = r#"SELECT ?item ?alpha2 ?codeEnd ?dissolved ?alpha3 ?label ?wikipedia ?tld ?ioc ?phone ?vehicle ?currency ?currencyName ?currencyCode ?currencySymbol ?driving ?area ?areaTime ?population ?populationTime ?flag ?map WHERE {
  ?item p:P297 ?codeStatement .
  ?codeStatement ps:P297 ?alpha2 ; wikibase:rank ?codeRank .
  FILTER(?codeRank != wikibase:DeprecatedRank)
  OPTIONAL { ?codeStatement pq:P582 ?codeEnd }
  OPTIONAL { ?item wdt:P576 ?dissolved }
  OPTIONAL { ?item wdt:P298 ?alpha3 }
  OPTIONAL { ?item rdfs:label ?labelEn FILTER(LANG(?labelEn) = "en") }
  OPTIONAL { ?item rdfs:label ?labelMul FILTER(LANG(?labelMul) = "mul") }
  BIND(COALESCE(?labelEn, ?labelMul) AS ?label)
  OPTIONAL { ?article schema:about ?item ; schema:isPartOf <https://en.wikipedia.org/> ; schema:name ?wikipedia }
  OPTIONAL {
    ?item wdt:P78 ?tldItem .
    OPTIONAL { ?tldItem rdfs:label ?tldEn FILTER(LANG(?tldEn) = "en") }
    OPTIONAL { ?tldItem rdfs:label ?tldMul FILTER(LANG(?tldMul) = "mul") }
    BIND(COALESCE(?tldEn, ?tldMul) AS ?tld)
  }
  OPTIONAL { ?item wdt:P984 ?ioc }
  OPTIONAL { ?item wdt:P474 ?phone }
  OPTIONAL { ?item wdt:P395 ?vehicle }
  OPTIONAL {
    ?item wdt:P38 ?currency .
    OPTIONAL { ?currency rdfs:label ?currencyEn FILTER(LANG(?currencyEn) = "en") }
    OPTIONAL { ?currency rdfs:label ?currencyMul FILTER(LANG(?currencyMul) = "mul") }
    BIND(COALESCE(?currencyEn, ?currencyMul) AS ?currencyName)
    OPTIONAL { ?currency wdt:P498 ?currencyCode }
    OPTIONAL { ?currency wdt:P5061 ?currencySymbol FILTER(LANG(?currencySymbol) IN ("mul", "en")) }
  }
  OPTIONAL { ?item wdt:P1622 ?driving }
  OPTIONAL { ?item p:P2046 ?areaStatement . ?areaStatement a wikibase:BestRank ; psn:P2046/wikibase:quantityAmount ?area . OPTIONAL { ?areaStatement pq:P585 ?areaTime } }
  OPTIONAL { ?item p:P1082 ?populationStatement . ?populationStatement a wikibase:BestRank ; ps:P1082 ?population ; pq:P585 ?populationTime }
  OPTIONAL { ?item wdt:P41 ?flag }
  OPTIONAL { ?item wdt:P242 ?map }
}
"#;
