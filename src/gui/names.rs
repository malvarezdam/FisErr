//! Nombres y descripciones de las opciones del cálculo.

use crate::config::{InputDistribution, PropagationMethod};
use crate::i18n::{Tr, t};

pub const PROPAGATION_METHODS: [(PropagationMethod, Tr); 5] = [
    (PropagationMethod::Linear, Tr("Lineal (derivadas parciales, GUM)", "Linear (partial derivatives, GUM)")),
    (PropagationMethod::SecondOrder, Tr("Segundo orden (GUM §5.1.2)", "Second order (GUM §5.1.2)")),
    (PropagationMethod::MonteCarlo, Tr("Monte Carlo (GUM Suplemento 1)", "Monte Carlo (GUM Supplement 1)")),
    (PropagationMethod::Kragten, Tr("Kragten (diferencias finitas)", "Kragten (finite differences)")),
    (PropagationMethod::MaxBound, Tr("Cota máxima (Σ|∂f/∂x|·σ)", "Maximum bound (Σ|∂f/∂x|·σ)")),
];

pub fn propagation_help(m: PropagationMethod) -> &'static str {
    use PropagationMethod as P;
    match m {
        P::Linear => t("σ_f = √(Σ (∂f/∂xᵢ)² σᵢ²) + covarianzas. El método estándar; exacto si f es lineal en el rango de los errores.", "σ_f = √(Σ (∂f/∂xᵢ)² σᵢ²) + covariances. The standard method; exact if f is linear over the range of the errors."),
        P::SecondOrder => t("Añade términos con derivadas segundas y terceras y corrige el valor esperado. Úsalo si f es muy curva o los errores relativos son grandes.", "Adds terms with second and third derivatives and corrects the expected value. Use it if f is strongly curved or the relative errors are large."),
        P::MonteCarlo => t("Simula muchas mediciones posibles y mira cómo se distribuye f. No supone linealidad; da intervalos asimétricos si corresponde.", "Simulates many possible measurements and looks at how f is distributed. Does not assume linearity; gives asymmetric intervals when appropriate."),
        P::Kragten => t("Mueve cada variable ±σ y mide el cambio de f. Equivale al lineal sin derivar; es el método de las guías EURACHEM.", "Shifts each variable by ±σ and measures the change in f. Equivalent to the linear method without derivatives; it is the method of the EURACHEM guides."),
        P::MaxBound => t("Suma de los errores en valor absoluto: una cota del peor caso, más grande que σ. Habitual en cursos introductorios; no es una incertidumbre estándar.", "Sum of the errors in absolute value: a worst-case bound, larger than σ. Common in introductory courses; it is not a standard uncertainty."),
    }
}

pub const DISTRIBUTIONS: [(InputDistribution, Tr); 3] = [
    (InputDistribution::Normal, Tr("Normal", "Normal")),
    (InputDistribution::Uniform, Tr("Uniforme", "Uniform")),
    (InputDistribution::Triangular, Tr("Triangular", "Triangular")),
];
