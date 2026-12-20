-- Statement labels are implicitly declared in the architecture region (LRM
-- 11.1), so two concurrent statements cannot share a label (LRM 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 77..78 s -> work.e(a).s@signal
-- CHECK-NEXT: 82..85 '0' -> overloaded(2)
-- CHECK-NEXT: e.vhd:89..90: error[DT0216]: l is already declared in this declarative region
-- CHECK-NEXT: e.vhd:73..74: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  l : s <= '0';
  l : process
  begin
    wait;
  end process;
end architecture;
