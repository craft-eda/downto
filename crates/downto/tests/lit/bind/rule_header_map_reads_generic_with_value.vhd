-- An actual of the generic map of a package header may read a generic
-- declared before the one it is associated with, wherever the map associates
-- that one (LRM 14.3.3.1). The prefix of an attribute name is not read (LRM
-- 14.4.1), nor always the right operand of a short-circuit operator (LRM
-- 9.2.2). The text does not order the associations of the elements of one
-- generic, so an element may read another.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p1 is
  generic (a, b : integer);
  generic map (b => a, a => 1);
end package;
package p2 is
  generic (n : integer; v : bit_vector(1 to 4));
  generic map (n => v'length, v => "0000");
end package;
package p3 is
  generic (a, b : boolean);
  generic map (a => true or b, b => false);
end package;
package p4 is
  generic (v : bit_vector(1 to 2));
  generic map (v(1) => '0', v(2) => v(1));
end package;
package p5 is
  generic (type t; type u);
  generic map (t => u, u => integer);
end package;
