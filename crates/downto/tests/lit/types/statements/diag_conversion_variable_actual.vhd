-- A variable actual is a variable name (LRM 4.2.2.1): a type conversion of
-- a variable name is one only for a formal of mode in or inout (LRM
-- 6.5.7.1), and is the whole expression for a formal of mode out.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:296..306: error[DT0341]: the actual for variable parameter x must be a name of a variable (LRM 4.2.2.1)
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  procedure take(variable x : in integer) is
  begin
  end procedure;

  procedure give(variable x : out integer) is
  begin
    x := 1;
  end procedure;
begin
  p : process is
    variable r : real := 1.0;
  begin
    take(integer(r));
    give(integer(r));
    wait;
  end process p;
end architecture a;
