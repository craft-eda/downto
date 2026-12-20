-- RISING_EDGE and FALLING_EDGE are predefined for BIT and BOOLEAN signals
-- (LRM 16.3).
-- RUN: downto types --overloads rising_edge t.vhd | FileCheck %s
-- CHECK: visible implicit rising_edge of std.standard.bit [std.standard.bit return std.standard.boolean]
-- CHECK: visible implicit rising_edge of std.standard.boolean [std.standard.boolean return std.standard.boolean]
-- FILE: t.vhd
package p is
end;
