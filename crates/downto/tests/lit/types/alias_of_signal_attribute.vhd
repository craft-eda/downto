-- A signal-valued attribute such as 'DELAYED denotes a signal, which an
-- alias may name.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: signal work.e(a).clk : std.standard.bit
-- CHECK-NEXT: alias work.e(a).late : object std.standard.bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal clk : bit;
  alias late is clk'delayed(1 ns);
begin
end;
