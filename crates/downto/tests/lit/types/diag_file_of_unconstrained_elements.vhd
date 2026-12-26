-- The values of a file are of a type whose elements and record fields all have a
-- known extent: an array with an open element, a record with an open field, one
-- that holds such a record, and a generic type are not (LRM 5.5.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:288..293: error[DT0308]: a file type cannot hold values of type words, which has an element subtype that is not fully constrained (LRM 5.5.1)
-- CHECK-NEXT: t.vhd:316..322: error[DT0308]: a file type cannot hold values of type packet, which is not fully constrained (LRM 5.5.1)
-- CHECK-NEXT: t.vhd:345..351: error[DT0308]: a file type cannot hold values of type nested, which is not fully constrained (LRM 5.5.1)
-- CHECK-NEXT: t.vhd:374..381: error[DT0308]: a file type cannot hold values of type packets, which has an element subtype that is not fully constrained (LRM 5.5.1)
-- CHECK-NEXT: t.vhd:404..405: error[DT0308]: a file type cannot hold values of the generic type g
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  generic (type g);
  type words is array (0 to 1) of bit_vector;
  type packet is record
    len : natural;
    data : bit_vector;
  end record;
  type nested is record
    p : packet;
  end record;
  type packets is array (natural range <>) of packet;
  type f1 is file of words;
  type f2 is file of packet;
  type f3 is file of nested;
  type f4 is file of packets;
  type f5 is file of g;
end;
