-- The actual for a variable parameter of any mode is a name denoting a
-- variable, and for a signal parameter a name denoting a signal (LRM
-- 4.2.2.1, 4.2.2.3): an aggregate is not a name, even of variables or
-- signals.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:459..467: error[DT0341]: an aggregate is not a name: the actual for variable parameter x must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:482..490: error[DT0341]: an aggregate is not a name: the actual for variable parameter x must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:502..510: error[DT0341]: an aggregate is not a name: the actual for variable parameter x must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:522..530: error[DT0341]: an aggregate is not a name: the actual for signal parameter x must be a name of a signal (LRM 4.2.2.1)
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s1, s2 : bit;

  procedure q_out(variable x : out bit_vector) is
  begin
  end procedure;

  procedure q_inout(variable x : inout bit_vector) is
  begin
    x := not x;
  end procedure;

  procedure q_in(variable x : in bit_vector) is
  begin
  end procedure;

  procedure r_in(signal x : in bit_vector) is
  begin
  end procedure;
begin
  p : process is
    variable v1, v2 : bit;
  begin
    q_out((v1, v2));
    q_inout((v1, v2));
    q_in((v1, v2));
    r_in((s1, s2));
    wait;
  end process p;
end architecture a;
