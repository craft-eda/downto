-- TO_STRING(TIME, TIME) and the REAL forms with digits and format are
-- predefined for those types alone (LRM 5.7).
-- RUN: downto types --overloads to_string t.vhd | FileCheck %s
-- CHECK: visible implicit to_string of std.standard.real [std.standard.real return std.standard.string]
-- CHECK: visible implicit to_string of std.standard.real [std.standard.real, std.standard.integer return std.standard.string]
-- CHECK: visible implicit to_string of std.standard.real [std.standard.real, std.standard.string return std.standard.string]
-- CHECK: visible implicit to_string of std.standard.time [std.standard.time return std.standard.string]
-- CHECK: visible implicit to_string of std.standard.time [std.standard.time, std.standard.time return std.standard.string]
-- FILE: t.vhd
package p is
end;
