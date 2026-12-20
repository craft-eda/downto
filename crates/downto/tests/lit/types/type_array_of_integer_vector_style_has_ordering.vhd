-- INTEGER_VECTOR is an ordinary one-dimensional array of a discrete
-- element: ordering and both forms of MINIMUM and MAXIMUM are predefined.
-- RUN: downto types --overloads maximum t.vhd | FileCheck %s
-- CHECK: visible implicit maximum of std.standard.integer_vector [std.standard.integer_vector return std.standard.integer]
-- CHECK: visible implicit maximum of std.standard.integer_vector [std.standard.integer_vector, std.standard.integer_vector return std.standard.integer_vector]
-- FILE: t.vhd
package p is
end;
