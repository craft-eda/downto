-- A null waveform element for guarded signals of kind bus and register
-- (LRM 10.5.2.2).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function resolve (v : bit_vector) return bit is
  begin
    return v(v'left);
  end function;
  signal bus_sig : resolve bit bus;
  signal reg_sig : resolve bit register;
begin
  process
  begin
    bus_sig <= null after 1 ns;
    reg_sig <= '1', null after 2 ns;
    wait;
  end process;
end;
