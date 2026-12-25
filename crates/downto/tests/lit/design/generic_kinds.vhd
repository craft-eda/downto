-- The request gives a root the values of generic constants only, so what its
-- generic types, subprograms and packages denote is unknown, each with a
-- warning, and so is each port subtype that reads one; the rest is known
-- (DS-4, DS-12, LRM 6.5.3, 6.5.4, 6.5.5, 6.5.6.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: what generic type data_t denotes: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generic type data_t denotes is not elaborated (in work.top(rtl))
-- CHECK-NEXT:   unknown 1: what generic subprogram same denotes: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generic subprogram same denotes is not elaborated (in work.top(rtl))
-- CHECK-NEXT:   unknown 2: what generic package w denotes: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generic package w denotes is not elaborated (in work.top(rtl))
-- CHECK-NEXT:   unknown 3: the subtype of port d: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port d is not evaluated (generic) (in work.top(rtl))
-- CHECK-NEXT:   unknown 4: the subtype of port e: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port e is not evaluated (generic) (in work.top(rtl))
-- CHECK-NEXT:   generic data_t : type is unknown 0 at
-- CHECK-NEXT:   generic same : subprogram is unknown 1 at
-- CHECK-NEXT:   generic w : package is unknown 2 at
-- CHECK-NEXT:   generic depth : type 0 = 2 at
-- CHECK-NEXT:   port d : in unknown 3, resolution unknown 3 at
-- CHECK-NEXT:   port e : in unknown 4, unresolved at
-- CHECK-NEXT:   port f : in type {{[0-9]+}}, unresolved at
-- FILE: t.vhd
package word is
  generic (n : positive := 8);
  subtype t is bit_vector(n - 1 downto 0);
end package;
entity top is
  generic (
    type data_t;
    function same (a, b : data_t) return boolean is <>;
    package w is new work.word generic map (<>);
    depth : positive := 2);
  port (
    d : in data_t;
    e : in w.t;
    f : in bit_vector(depth - 1 downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
