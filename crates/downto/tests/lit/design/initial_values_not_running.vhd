-- The initial values of a process are evaluated by elaboration, so one that
-- needs a function of the design or the range of an open port is unknown there.
-- The same expression in a statement is given as it is (DS-5, DS-12, LRM
-- 14.5.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: an index range of port op: unconstrained, DT0600 at t.vhd:{{[0-9.]+}}: an index range of port op is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the initial value of variable a: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the initial value of variable a is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the initial value of variable b: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the initial value of variable b is not evaluated (unsupported) (in work.top(rtl))
-- CHECK-NEXT: port op : in type 2, unresolved at
-- CHECK-NEXT: signal q : type 3, unresolved at
-- CHECK-NEXT: process p in block 0: process on list op at
-- CHECK-NEXT: variable a : type 3 = unknown 1 at
-- CHECK-NEXT: variable b : type 3 = unknown 2 at
-- CHECK-NEXT: q <= op'length : type 4
-- CHECK-NEXT: a := "000" (1 to 3)'length : type 4
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: an index range of port op is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the initial value of variable a is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the initial value of variable b is not evaluated (unsupported) (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (op : in bit_vector);
end entity;
architecture rtl of top is
  function ff(n : natural) return bit_vector is
    variable v : bit_vector(1 to n);
  begin
    return v;
  end function;
  signal q : integer;
begin
  p : process (op)
    variable a : integer := ff(3)'length;
    variable b : integer := op'length;
  begin
    q <= op'length;
    a := ff(3)'length;
  end process;
end architecture;
