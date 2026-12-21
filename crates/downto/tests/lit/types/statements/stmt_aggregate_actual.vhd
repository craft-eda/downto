-- The actual for a constant parameter is an expression (LRM 4.2.2.1), so
-- an aggregate of variables or signals may be one.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s1, s2 : bit;

  procedure c_in(constant x : in bit_vector) is
  begin
  end procedure;

  procedure d_in(x : in bit_vector) is
  begin
  end procedure;
begin
  p : process is
    variable v1, v2 : bit;
  begin
    c_in((v1, v2));
    d_in((s1, s2));
    d_in((v1, s1));
    wait;
  end process p;
end architecture a;
