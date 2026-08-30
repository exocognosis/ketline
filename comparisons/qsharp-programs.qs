operation PhaseEstimation() : Result[] {
    use qs = Qubit[2];
    Ry(3.141592653589793, qs[1]);
    H(qs[0]);
    CZ(qs[0], qs[1]);
    Adjoint H(qs[0]);
    let result = [M(qs[0]), M(qs[1])];
    ResetAll(qs);
    return result;
}

operation GroverTwoQubit() : Result[] {
    use qs = Qubit[2];
    H(qs[0]);
    H(qs[1]);
    CZ(qs[0], qs[1]);
    H(qs[0]);
    H(qs[1]);
    X(qs[0]);
    X(qs[1]);
    CZ(qs[0], qs[1]);
    X(qs[0]);
    X(qs[1]);
    H(qs[0]);
    H(qs[1]);
    let result = [M(qs[0]), M(qs[1])];
    ResetAll(qs);
    return result;
}

operation RepetitionCodeCorrection() : Result[] {
    use qs = Qubit[5];
    X(qs[0]);
    CNOT(qs[0], qs[1]);
    CNOT(qs[0], qs[2]);
    X(qs[1]);
    CNOT(qs[0], qs[3]);
    CNOT(qs[1], qs[3]);
    CNOT(qs[1], qs[4]);
    CNOT(qs[2], qs[4]);
    let s0 = M(qs[3]);
    let s1 = M(qs[4]);
    if s0 == One {
        if s1 == One {
            X(qs[1]);
        } else {
            X(qs[0]);
        }
    } elif s1 == One {
        X(qs[2]);
    }
    let result = [M(qs[0]), M(qs[1]), M(qs[2])];
    ResetAll(qs);
    return result;
}
