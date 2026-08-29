use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    Unitary,
    Measure,
    Reset,
    Classical,
}

impl Effect {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "unitary" => Some(Self::Unitary),
            "measure" => Some(Self::Measure),
            "reset" => Some(Self::Reset),
            "classical" => Some(Self::Classical),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unitary => "unitary",
            Self::Measure => "measure",
            Self::Reset => "reset",
            Self::Classical => "classical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKey {
    Qubits,
    TempQubits,
    Depth,
    Gates,
    Measurements,
}

impl ResourceKey {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "qubits" => Some(Self::Qubits),
            "temp_qubits" => Some(Self::TempQubits),
            "depth" => Some(Self::Depth),
            "gates" => Some(Self::Gates),
            "measurements" => Some(Self::Measurements),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Qubits => "qubits",
            Self::TempQubits => "temp_qubits",
            Self::Depth => "depth",
            Self::Gates => "gates",
            Self::Measurements => "measurements",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Contract {
    pub key: ResourceKey,
    pub max: u64,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub operation_count: usize,
    pub expanded_call_count: usize,
    pub expanded_loop_iterations: u64,
    pub fixed_collection_count: usize,
    pub effects: BTreeSet<Effect>,
    pub contracts: Vec<Contract>,
    pub logical_error_target: Option<f64>,
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct Statement {
    pub kind: StatementKind,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub enum StatementKind {
    Allocate {
        name: String,
        logical_model: Option<String>,
    },
    Copy {
        target: String,
        source: String,
    },
    Move {
        target: String,
        source: String,
    },
    AssertType {
        value: String,
        expected: ValueType,
    },
    Gate {
        gate: String,
        qubits: Vec<String>,
    },
    Measure {
        result: String,
        qubit: String,
    },
    Reset {
        qubit: String,
    },
    Release {
        qubit: String,
    },
    Output {
        bit: String,
    },
    If {
        condition: String,
        then_branch: Vec<Statement>,
        else_branch: Vec<Statement>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueType {
    Qubit,
    Bit,
}

impl ValueType {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "Qubit" => Some(Self::Qubit),
            "Bit" => Some(Self::Bit),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Qubit => "Qubit",
            Self::Bit => "Bit",
        }
    }
}
