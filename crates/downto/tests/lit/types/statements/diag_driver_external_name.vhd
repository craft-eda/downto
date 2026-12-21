-- A procedure declared outside a process drives no signal through an
-- external name: only its formal signal parameters (LRM 10.5.2.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:101..132: error[DT0337]: the external name of s is not a parameter: a procedure declared outside a process drives only its signal parameters (LRM 10.5.2.2)
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s : bit;

  procedure poke is
  begin
    << signal .e.s : bit >> <= '1';
  end procedure;
begin
end architecture a;
