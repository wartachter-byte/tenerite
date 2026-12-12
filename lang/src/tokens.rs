enum Token {
	ID(str),
	NUM(f64, Unit),
}

enum Unit {
	PIXELS,
	FLOAT,
	
	ROOTET,
	PARENTET,
	PERCT,
}
