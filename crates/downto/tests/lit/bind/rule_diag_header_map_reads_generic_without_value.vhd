-- The generic map of a package header associates each generic in the order of
-- the generic clause (LRM 14.3.3.1), and the generics are in scope there (LRM
-- 12.2). An actual that reads the generic it is associated with, or a later
-- one, whose default counts as its actual, reads an object without a value
-- (LRM 14.4.1). A generic of an enclosing declaration with the same name is
-- hidden (LRM 12.3).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:64..65: error[DT0224]: generic k is associated with a value read from k itself, which has none yet (LRM 14.3.3.2, 14.4.1)
-- CHECK: t.vhd:174..175: error[DT0224]: generic b is read here for the association of a, which is elaborated before that of b, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK: t.vhd:182..183: error[DT0224]: generic c is read here for the association of a, which is elaborated before that of c, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK: t.vhd:282..283: error[DT0224]: generic n is read here for the association of t, which is elaborated before that of n, so it has no value yet (LRM 14.3.3.1, 14.4.1)
-- CHECK: t.vhd:444..445: error[DT0224]: generic k is associated with a value read from k itself, which has none yet (LRM 14.3.3.2, 14.4.1)
-- CHECK-NOT: error
-- FILE: t.vhd
package p1 is
  generic (k : integer := 3);
  generic map (k => k);
end package;
package p2 is
  generic (a, b : integer; c : integer := 2);
  generic map (b => 1, a => abs (b) + p2.c);
end package;
package p3 is
  generic (type t; n : integer);
  generic map (t => bit_vector(1 to n), n => 3);
end package;
entity e is
  generic (k : integer := 7);
end entity;
architecture a of e is
  package p is
    generic (k : integer);
    generic map (k + 1);
  end package p;
begin
end architecture;
