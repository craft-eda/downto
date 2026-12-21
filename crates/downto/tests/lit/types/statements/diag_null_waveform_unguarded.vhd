-- A null waveform element is only for a guarded signal (LRM 10.5.2.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:251..265: error[DT0344]: plain is not a guarded signal: only a guarded signal takes a null waveform element (LRM 10.5.2.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function resolve (v : bit_vector) return bit is
  begin
    return v(v'left);
  end function;
  signal plain : bit;
  signal guarded_bus : resolve bit bus;
begin
  process
  begin
    guarded_bus <= null;
    plain <= null;
    wait;
  end process;
end;
