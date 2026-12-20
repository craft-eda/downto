-- A guarded block already declares GUARD implicitly (LRM 11.2), so an explicit
-- GUARD signal in its declarative part is a duplicate (LRM 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 28..35 boolean -> std.standard.boolean@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 68..69 e -> work.e@entity
-- CHECK-NEXT: 92..94 en -> work.e.en@port
-- CHECK-NEXT: 115..122 boolean -> std.standard.boolean@type
-- CHECK-NEXT: e.vhd:107..112: error[DT0208]: guard is already declared in this declarative region
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  port (en : in boolean);
end entity;
architecture a of e is
begin
  b : block (en)
    signal guard : boolean;
  begin
  end block;
end architecture;
