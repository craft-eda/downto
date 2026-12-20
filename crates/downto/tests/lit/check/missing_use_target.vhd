use work.nowhere.all;
package p is
  constant x : integer := 1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 61..62 Literal : integer
-- CHECK: input.vhd:9..16: error[DT0202]: no matching primary unit in this library
