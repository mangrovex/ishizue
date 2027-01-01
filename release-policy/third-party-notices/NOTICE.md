# Avisos de terceros de Ishizue

Este conjunto cubre los 284 crates de los grafos de dependencias normales para los binarios de Ishizue en Linux ARM64 y x86-64, y los cinco paquetes npm identificados en el bundle de la aplicación. Los textos y avisos se conservan en sus directorios por paquete y versión. El [inventario de procedencia](sources.json) enlaza cada texto con su origen y su SHA-256 y registra los hashes de los locks.

Para los paquetes con licencias alternativas, la declaración del publicador se conserva en el inventario. Para **cms 0.2.3** y **p12-keystore 0.2.1** se incluye el texto oficial de Apache 2.0, una opción que ambos publicadores declaran en el README del commit exacto. Los textos MIT de **cookie-factory 0.3.3** y el aviso REUSE que contiene su atribución proceden de su commit. Para **crc-catalog 2.5.0** se conservan sus textos MIT y Apache 2.0 de su directorio upstream LICENSES.

El conjunto cubre el alcance del paquete de aplicación revisado. Las imágenes OCI tienen inventarios separados y requieren revisión según la forma en que se distribuyan. El cotejo con los binarios y el bundle del candidato final permanece en el gate 1K.
