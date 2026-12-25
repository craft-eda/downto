-- The header of a generic-mapped subprogram is elaborated as that of a
-- package (LRM 14.4.2.2, 14.3.3.1): an actual of its generic map that reads
-- the generic it is associated with, or a later one, reads an object without
-- a value (LRM 14.3.3.2, 14.4.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:137..138: error[DT0224]: generic n is associated with a value read from n itself, which has none yet (LRM 14.3.3.2, 14.4.1)
-- CHECK-NEXT: t.vhd:102..103: note: declared here
-- CHECK-NEXT: t.vhd:303..304: error[DT0224]: generic m is read here for the association of k, which is elaborated before that of m, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK-NEXT: t.vhd:268..269: note: declared here
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  constant n : integer := 5;
  function f
    generic (n : integer)
    generic map (n => n)
    parameter (x : integer) return integer is
  begin
    return x + n;
  end function;
  procedure p
    generic (k : integer; m : integer)
    generic map (k => m + 1, m => 1) is
  begin
  end procedure;
begin
end architecture;
