-- In an index that the rule for an implicit sensitivity set leaves out, strict
-- mode reports what the index reads: no array whose range or type an attribute
-- looks at, but the signal of an attribute for an event or a last value, and the
-- actual of a function of a type (LRM 10.2, 16.2.2 to 16.2.4, DT0921).
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal i, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal v, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal s, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal v, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0921]: the implicit sensitivity set does not have the signal s, which is in an index expression in the prefix of a selected name or a slice name (LRM 10.2)
-- CHECK-NOT: DT0921
-- FILE: t.vhd
entity e is
  port (i : in integer range 0 to 3; v : in bit_vector(3 downto 0); s : in bit; q : out bit_vector(0 to 6));
end entity;
architecture a of e is
  type rec is record f : bit; end record;
  type recs is array (0 to 3) of rec;
  signal m : recs;
begin
  q(0) <= m(i + v'length - 4).f;
  q(1) <= m(i + v'subtype'low).f;
  parts : for k in 0 to 0 generate
    q(2) <= m(i + v(k downto 0)'length - 1).f;
  end generate;
  -- These read the signal of their prefix.
  q(3) <= m(boolean'pos(v'event)).f;
  q(4) <= m(bit'pos(s'last_value)).f;
  q(5) <= m(boolean'pos(v'stable(1 ns))).f;
  -- And this one the value of its actual.
  q(6) <= m(bit'pos(s)).f;
end architecture;
