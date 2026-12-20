-- Extended identifiers compare exactly and differ from basic identifiers.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: work.\My Unit\ entity
-- CHECK-NEXT: arch a
-- CHECK-NEXT: deps work.\My Unit\
-- CHECK-NEXT: work.\my unit\ missing
-- CHECK-NEXT: arch b
-- CHECK: error[DT0202]: no design unit work.\my unit\
-- FILE: e.vhd
entity \My Unit\ is
end;
architecture a of \My Unit\ is
begin
end;
architecture b of \my unit\ is
begin
end;
