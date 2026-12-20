-- BOOLEAN has the logical operators and NOT (LRM 9.2.2), and is the result
-- type of every relational operator (9.2.3). Its predefined operations are
-- implicit declarations of STD.STANDARD (16.3), so here they show through
-- the probe of the use site.
-- RUN: downto types --overloads xor t.vhd | FileCheck %s
-- CHECK: visible implicit "xor" of std.standard.boolean [std.standard.boolean, std.standard.boolean return std.standard.boolean]
-- CHECK: visible implicit "xor" of std.standard.boolean_vector [std.standard.boolean, std.standard.boolean_vector return std.standard.boolean_vector]
-- CHECK: visible implicit "xor" of std.standard.boolean_vector [std.standard.boolean_vector return std.standard.boolean]
-- CHECK: visible implicit "xor" of std.standard.boolean_vector [std.standard.boolean_vector, std.standard.boolean return std.standard.boolean_vector]
-- CHECK: visible implicit "xor" of std.standard.boolean_vector [std.standard.boolean_vector, std.standard.boolean_vector return std.standard.boolean_vector]
-- FILE: t.vhd
package p is
end;
