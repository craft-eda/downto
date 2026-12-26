-- By default a file may hold a subtype that gives the ranges its base type
-- leaves open in an element (DT0919 of the strict mode table; LRM 5.5.1).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
  subtype pair is words(0 to 1)(0 to 7);
  type packet is record
    data : bit_vector;
  end record;
  subtype short is packet(data(0 to 7));
  type f1 is file of pair;
  type f2 is file of short;
end;
