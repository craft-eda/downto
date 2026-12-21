-- No waveform of a concurrent signal assignment has a null element, even
-- one with a guarded target (LRM 11.6). NVC 1.23.1 and GHDL 6.1.0 reject
-- the null element for the signal that is not guarded, and accept the
-- three guarded assignments, against the text.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:200..204: error[DT0372]: a null waveform element cannot appear in a concurrent signal assignment (LRM 11.6)
-- CHECK-NEXT: t.vhd:256..260: error[DT0372]: a null waveform element cannot appear in a concurrent signal assignment (LRM 11.6)
-- CHECK-NEXT: t.vhd:295..299: error[DT0372]: a null waveform element cannot appear in a concurrent signal assignment (LRM 11.6)
-- CHECK-NEXT: t.vhd:329..333: error[DT0372]: a null waveform element cannot appear in a concurrent signal assignment (LRM 11.6)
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
  signal d, p : bit;
begin
  p <= null;
  b : block (d = '1') is
  begin
    g <= guarded null;
    g <= guarded '1' after 1 ns, null after 2 ns;
    g <= guarded null when d = '0' else '1';
  end block;
end;
