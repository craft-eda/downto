-- TO_BSTRING, TO_OSTRING and TO_HSTRING, and the TO_BINARY_STRING family
-- of aliases, are predefined for BIT_VECTOR (LRM 5.3.2.4, 16.3).
-- RUN: downto types --overloads to_ostring t.vhd | FileCheck %s
-- CHECK: visible implicit to_ostring of std.standard.bit_vector [std.standard.bit_vector return std.standard.string]
-- FILE: t.vhd
package p is
end;
