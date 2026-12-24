-- A choice of an aggregate in the generic map of a package header may read a
-- generic declared before the one associated (LRM 14.3.3.1). The prefix of
-- an attribute name is not read (LRM 14.4.1), and a simple name can be that
-- of a record element, which is no generic (LRM 9.3.3.1).
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package t is
  type r is record
    b : bit;
  end record;
end package;
package p1 is
  generic (n : natural; a : bit_vector);
  generic map (a => (1 to n => '0'), n => 1);
end package;
package p2 is
  generic (a : bit_vector; b : bit_vector(0 to 1));
  generic map (a => (b'range => '0'), b => "00");
end package;
package p3 is
  generic (a : work.t.r; b : natural);
  generic map (a => (b => '0'), b => 1);
end package;
