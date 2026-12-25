-- The text of an expression that 64 or more others enclose is cut after 40
-- characters, so the listing of a chain of names grows with its length and
-- not with its square: here the prefixes of a chain of 70 slices, of which
-- the one of 7 slices is enclosed by 63. A shorter text stays whole.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK:   81..146 c(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6) : std.standard.string slice
-- CHECK-NEXT:   81..138 c(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6) : std.standard.string slice
-- CHECK-NEXT:   81..130 c(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6 ... : std.standard.string slice
-- CHECK-NEXT:   81..122 c(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6 ... : std.standard.string slice
-- CHECK-NEXT:   81..114 c(1 to 6)(1 to 6)(1 to 6)(1 to 6) : std.standard.string slice
-- CHECK-NEXT:   81..106 c(1 to 6)(1 to 6)(1 to 6) : std.standard.string slice
-- CHECK-NEXT:   81..98 c(1 to 6)(1 to 6) : std.standard.string slice
-- CHECK-NEXT:   81..90 c(1 to 6) : std.standard.string slice
-- CHECK-NEXT:   81..82 c : std.standard.string
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant c : string(1 to 6) := "abcdef";
  constant r : string := c(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6);
end package;
