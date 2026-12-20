-- A guarded block implicitly declares the signal GUARD at the start of its
-- declarative part (LRM 11.2); an unguarded block does not.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label b block
-- CHECK-NEXT: 1 label c block
-- CHECK-NEXT: 2 signal clk : (subtype bit)
-- CHECK-NEXT: block b
-- CHECK-NEXT: 0 ports
-- CHECK-NEXT: 0 signal p in : (subtype bit)
-- CHECK-NEXT: 1 signal guard : boolean implicit
-- CHECK-NEXT: 2 signal inner : (subtype bit)
-- CHECK-NEXT: block c
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is end;
architecture a of e is
  signal clk : bit;
begin
  b : block (clk = '1') is
    port (p : in bit);
    port map (p => clk);
    signal inner : bit;
  begin
    inner <= guarded p;
  end block;
  c : block is begin end block;
end;
