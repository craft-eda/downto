-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: signal work.e(a).bus_s : std.standard.bit_vector(31 downto 0)
-- CHECK-NEXT: alias work.e(a).top : object std.standard.bit_vector(3 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal bus_s : bit_vector(31 downto 0);
  alias top : bit_vector(3 downto 0) is bus_s(31 downto 28);
begin
end;
