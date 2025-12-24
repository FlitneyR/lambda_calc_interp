(\
    # echo Starting ... >&2;
    cat test/declarations.lambda;
    # echo Ready >&2;
    # echo >&2;
    cat
)\
| cargo run --quiet --release
