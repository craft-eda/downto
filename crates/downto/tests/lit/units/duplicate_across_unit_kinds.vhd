-- Primary units of every kind share one name space per library.
-- RUN: not downto units a.vhd 2>&1 | FileCheck %s
-- CHECK: work.x entity
-- CHECK-NEXT: work.x package
-- CHECK: error[DT0201]: duplicate design unit work.x
-- CHECK: error[DT0201]: duplicate design unit work.x
-- FILE: a.vhd
entity x is
end entity;
package x is
end package;
