-- A port whose type is not declared is unknown because of an error, which
-- the error itself explains: this stage adds no warning (DS-12, LRM 6.5.2,
-- 12.3). The other ports are known.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   unknown 0: the subtype of port d: error, DT0206 at t.vhd:{{[0-9.]+}}: missing_t is not declared
-- CHECK-NEXT:   port d : in unknown 0, resolution unknown 0 at
-- CHECK-NEXT:   port e : in type {{[0-9]+}}, unresolved at
-- CHECK-NOT: DT0600
-- FILE: t.vhd
entity top is
  port (
    d : in missing_t;
    e : in bit);
end entity;
architecture rtl of top is
begin
end architecture;
