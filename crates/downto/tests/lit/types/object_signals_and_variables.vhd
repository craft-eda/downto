-- Objects declared in an architecture and a process are typed.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: signal work.e(a).clk : std.standard.bit
-- CHECK-NEXT: signal work.e(a).data : std.standard.bit_vector(7 downto 0)
-- CHECK-NEXT: variable work.e(a).process#1.n : std.standard.integer range 0 to 3
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal clk : bit;
  signal data : bit_vector(7 downto 0);
begin
  process
    variable n : integer range 0 to 3;
  begin
    wait;
  end process;
end;
