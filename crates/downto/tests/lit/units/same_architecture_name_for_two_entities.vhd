-- Architecture names are scoped by their entity.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: work.a entity
-- CHECK-NEXT: arch rtl
-- CHECK-NEXT: deps work.a
-- CHECK-NEXT: work.b entity
-- CHECK-NEXT: arch rtl
-- CHECK-NEXT: deps work.b
-- FILE: e.vhd
entity a is
end;
entity b is
end;
architecture rtl of a is
begin
end;
architecture rtl of b is
begin
end;
