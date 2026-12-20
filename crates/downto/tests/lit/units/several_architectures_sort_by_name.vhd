-- Architectures are listed by name under their entity.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: work.e entity
-- CHECK-NEXT: arch aa
-- CHECK-NEXT: deps work.e
-- CHECK-NEXT: arch zz
-- CHECK-NEXT: deps work.e
-- FILE: e.vhd
entity e is
end entity;
architecture zz of e is
begin
end;
architecture aa of E is
begin
end;
