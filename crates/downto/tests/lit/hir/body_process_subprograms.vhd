-- Subprogram bodies declared in a process are nested bodies of the process.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label p process
-- CHECK-NEXT: 1 signal s : (subtype bit)
-- CHECK-NEXT: 2 signal t : (subtype bit)
-- CHECK-NEXT: 3 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: process p
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: p: process
-- CHECK-NEXT: body process p
-- CHECK-NEXT: 0 procedure tick body
-- CHECK-NEXT: call tick
-- CHECK-NEXT: wait
-- CHECK-NEXT: body procedure tick
-- CHECK-NEXT: signal-assign s <= [(not s)]
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  p : process
    procedure tick is
    begin
      s <= not s;
    end procedure;
  begin
    tick;
    wait;
  end process;
end architecture;
