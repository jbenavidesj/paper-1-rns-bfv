// Exhaustive toy-model experiment for the joint (e,k) dependence in BFV.
// Parameters: Q=5, N=4, M=1, E=1; t is supplied on the command line.
// Enumerates every ternary secret with support exactly two, every canonical
// c0,c1 in [0,Q)^N, and every message m in [-M,M]^N.
// This is a toy-model experiment, not a cryptographic security evaluation.
#include <array>
#include <cstdlib>
#include <iostream>
#include <stdexcept>

namespace {
constexpr int Q = 5;
constexpr int N = 4;
constexpr int M = 1;
constexpr int E = 1;
constexpr int H = 2;
using Vec = std::array<int, N>;

Vec decode_base(int value, int base, int shift = 0) {
    Vec out{};
    for (int i = 0; i < N; ++i) {
        out[i] = value % base - shift;
        value /= base;
    }
    return out;
}

int mod_centered(int value) {
    const int residue = ((value % Q) + Q) % Q;
    return residue <= Q / 2 ? residue : residue - Q;
}

Vec negacyclic_mul(const Vec& a, const Vec& b) {
    Vec out{};
    for (int i = 0; i < N; ++i) {
        for (int j = 0; j < N; ++j) {
            int k = i + j;
            int sign = 1;
            if (k >= N) {
                k -= N;
                sign = -1;
            }
            out[k] += sign * a[i] * b[j];
        }
    }
    return out;
}

void print_vec(const char* label, const Vec& value) {
    std::cout << label << "=[";
    for (int i = 0; i < N; ++i) {
        if (i) std::cout << ',';
        std::cout << value[i];
    }
    std::cout << "]\\n";
}

struct Witness {
    Vec s{}, c0{}, c1{}, m{}, e{}, w{}, k{}, qt{};
};
} // namespace

int main(int argc, char** argv) {
    const int t = argc > 1 ? std::atoi(argv[1]) : 2;
    if (t < 2 || t >= Q) {
        std::cerr << "Usage: " << argv[0] << " [t], with 2 <= t < 5\\n";
        return 2;
    }
    if (2 * E >= Q) {
        std::cerr << "The centered error representative would not be unique.\\n";
        return 2;
    }

    const int delta = Q / t;
    const int r = Q % t;
    constexpr int count_c = 625; // Q^N
    constexpr int count_m = 81;  // (2M+1)^N

    long long total = 0;
    long long feasible = 0;
    long long best = -1;
    Witness witness{};

    // Six choices of support, four sign assignments per support: 24 secrets.
    for (int mask = 0; mask < (1 << N); ++mask) {
        if (__builtin_popcount(static_cast<unsigned>(mask)) != H) continue;
        for (int signs = 0; signs < (1 << H); ++signs) {
            Vec s{};
            int sign_index = 0;
            for (int i = 0; i < N; ++i) {
                if ((mask >> i) & 1) {
                    s[i] = ((signs >> sign_index) & 1) ? 1 : -1;
                    ++sign_index;
                }
            }

            for (int ic0 = 0; ic0 < count_c; ++ic0) {
                const Vec c0 = decode_base(ic0, Q);
                for (int ic1 = 0; ic1 < count_c; ++ic1) {
                    const Vec c1 = decode_base(ic1, Q);
                    const Vec c1s = negacyclic_mul(c1, s);

                    for (int im = 0; im < count_m; ++im) {
                        const Vec m = decode_base(im, 2 * M + 1, M);
                        ++total;

                        Vec w{}, e{}, k{};
                        bool compatible = true;
                        for (int i = 0; i < N; ++i) {
                            w[i] = c0[i] + c1s[i] - delta * m[i];
                            e[i] = mod_centered(w[i]);
                            if (std::abs(e[i]) > E) {
                                compatible = false;
                                break;
                            }
                            const int numerator = w[i] - e[i];
                            if (numerator % Q != 0) {
                                throw std::logic_error("w-e is not divisible by Q");
                            }
                            k[i] = numerator / Q;
                        }
                        if (!compatible) continue;
                        ++feasible;

                        const Vec me = negacyclic_mul(m, e);
                        const Vec mw = negacyclic_mul(m, w);
                        const Vec ew = negacyclic_mul(e, w);
                        const Vec ee = negacyclic_mul(e, e);
                        Vec qt{};
                        for (int i = 0; i < N; ++i) {
                            qt[i] = 2 * Q * me[i] - 2 * r * mw[i]
                                  + t * (2 * ew[i] - ee[i]);
                        }
                        for (int i = 0; i < N; ++i) {
                            const long long magnitude = std::abs(qt[i]);
                            if (magnitude > best) {
                                best = magnitude;
                                witness = {s, c0, c1, m, e, w, k, qt};
                            }
                        }
                    }
                }
            }
        }
    }

    const int w_bound = (H + 1) * (Q - 1) + delta * M;
    const long long rectangular_bound =
        2LL * Q * N * M * E
        + 2LL * r * N * M * w_bound
        + 1LL * t * (2 * N * E * w_bound + N * E * E);

    std::cout << "Q=" << Q << " N=" << N << " t=" << t
              << " Delta=" << delta << " r=" << r
              << " M=" << M << " E=" << E << " h=" << H << '\\n';
    std::cout << "secrets=24 total=" << total << " feasible=" << feasible
              << " exhaustive_max=" << best
              << " rectangular_bound=" << rectangular_bound << '\\n';
    print_vec("s", witness.s);
    print_vec("c0", witness.c0);
    print_vec("c1", witness.c1);
    print_vec("m", witness.m);
    print_vec("e", witness.e);
    print_vec("w", witness.w);
    print_vec("k", witness.k);
    print_vec("QT", witness.qt);
    return 0;
}
