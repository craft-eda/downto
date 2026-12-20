-- Two architectures with one name for the same entity are duplicates.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity
-- CHECK-NEXT: arch rtl e.vhd:24..59
-- CHECK-NEXT: deps work.e
-- CHECK-NEXT: arch rtl e.vhd:60..95
-- CHECK: e.vhd:37..40: error[DT0201]: duplicate design unit work.e(rtl)
-- CHECK: e.vhd:73..76: error[DT0201]: duplicate design unit work.e(rtl)
-- FILE: e.vhd
entity e is
end entity;
architecture rtl of e is
begin
end;
architecture RTL of e is
begin
end;
