-- An object an element of an aggregate target names is updated as a
-- target is: a variable or signal parameter of mode in, a port of mode in
-- and a port of mode linkage cannot be (LRM 6.5.2), and a procedure
-- declared outside a process drives only its signal parameters (LRM
-- 10.5.2.2). NVC 1.23.1 and GHDL 6.1.0 reject each of the five.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:262..264: error[DT0336]: vi is a variable parameter of mode in: it cannot be updated by a variable assignment (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:365..367: error[DT0336]: si is a signal parameter of mode in: it cannot be updated by a signal assignment (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:448..449: error[DT0337]: t is not a parameter: a procedure declared outside a process drives only its signal parameters (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:507..508: error[DT0336]: i is a port of mode in: it cannot be updated by a signal assignment (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:527..528: error[DT0336]: l is a port of mode linkage: it cannot be updated by a signal assignment (LRM 6.5.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity m is
  port (i : in bit; o : out bit; l : linkage bit);
end entity;
architecture a of m is
  signal s : bit_vector(0 to 1);
  signal t : bit;
  procedure pv(variable vi : in bit; variable vo : out bit) is
    variable w : bit_vector(0 to 1);
  begin
    (vi, vo) := w;
  end procedure;
  procedure ps(signal si : in bit; signal so : out bit) is
  begin
    (si, so) <= s;
  end procedure;
  procedure pd(signal so : out bit) is
  begin
    (t, so) <= s;
  end procedure;
begin
  process
  begin
    (i, o) <= s;
    (o, l) <= s;
    wait;
  end process;
end architecture;
