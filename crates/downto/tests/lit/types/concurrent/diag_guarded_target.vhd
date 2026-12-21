-- An assignment that is not guarded has no guarded target, and a target
-- is either guarded or unguarded (LRM 11.6). NVC 1.23.1 and GHDL 6.1.0
-- reject both assignments.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:280..281: error[DT0371]: g is a guarded signal: only a guarded assignment can have a guarded target (LRM 11.6)
-- CHECK-NEXT: t.vhd:292..298: error[DT0371]: the target names guarded and unguarded signals: it must be either a guarded or an unguarded target (LRM 11.6)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function resolve (v : bit_vector) return bit is
  begin
    return v(v'left);
  end function;
  signal g : resolve bit bus;
  signal h : resolve bit register;
  signal p : bit;
  signal d : bit;
begin
  b : block (d = '1') is
  begin
    g <= d;
    (g, p) <= guarded bit_vector'("01");
  end block;
end;
