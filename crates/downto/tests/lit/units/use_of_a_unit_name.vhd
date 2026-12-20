-- `use library.unit` makes any primary unit visible and depends on it.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: work.p package
-- CHECK-NEXT: deps work.e
-- FILE: e.vhd
entity e is
end;
use work.e;
package p is
end;
