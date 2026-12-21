-- The actual of a signal parameter is a name of a signal, of a variable
-- parameter a name of a variable (LRM 4.2.2.1); a loop parameter is a
-- constant (LRM 10.10).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:269..270: error[DT0341]: c is a constant: the actual for signal parameter x must be a signal (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:280..287: error[DT0341]: the actual for signal parameter x must be a name of a signal (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:297..302: error[DT0341]: the actual for variable parameter x must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:312..313: error[DT0341]: the actual for variable parameter x must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:350..351: error[DT0341]: i is a loop parameter: the actual for variable parameter x must be a variable (LRM 4.2.2.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal s : bit;
  constant c : bit := '0';
  procedure ps (signal x : in bit) is begin end procedure;
  procedure pv (variable x : inout integer) is begin end procedure;
begin
  process
    variable v : integer;
  begin
    ps(c);
    ps(s and s);
    pv(v + 1);
    pv(0);
    for i in 0 to 1 loop
      pv(i);
    end loop;
    ps(s);
    pv(v);
    wait;
  end process;
end;
