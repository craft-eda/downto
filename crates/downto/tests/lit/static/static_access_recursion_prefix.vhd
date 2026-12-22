-- Types that name each other only through the designated type of an access
-- type form no cycle (LRM 5.4.2): arrays and subtypes of them keep the
-- static class of their own constraints (LRM 9.4.2).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type ptr : subtype local
-- CHECK-NEXT:   type node : subtype local
-- CHECK-NEXT:   type node : subtype unknown
-- CHECK-NEXT:   109..115 0 to 3 : local
-- CHECK-NEXT:   109..110 0 : local
-- CHECK-NEXT:   114..115 3 : local
-- CHECK-NEXT:   type arr : subtype local
-- CHECK-NEXT:   153..159 0 to 2 : local
-- CHECK-NEXT:   153..154 0 : local
-- CHECK-NEXT:   158..159 2 : local
-- CHECK-NEXT:   subtype s : subtype local
-- CHECK-NEXT:   type r : subtype local
-- CHECK-NEXT:   207..220 0 to s'length : local
-- CHECK-NEXT:   207..208 0 : local
-- CHECK-NEXT:   212..220 s'length : local
-- CHECK-NEXT:   type p2 : subtype local
-- CHECK-NEXT:   type n1 : subtype local
-- CHECK-NEXT:   type n2 : subtype local
-- CHECK-NEXT:   type n2 : subtype unknown
-- CHECK-NEXT:   type parr : subtype local
-- CHECK-NEXT:   359..365 0 to 1 : local
-- CHECK-NEXT:   359..360 0 : local
-- CHECK-NEXT:   364..365 1 : local
-- CHECK-NEXT:   type r2 : subtype local
-- CHECK-NEXT:   393..409 0 to parr'length : local
-- CHECK-NEXT:   393..394 0 : local
-- CHECK-NEXT:   398..409 parr'length : local
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type node;
  type ptr is access node;
  type node is record
    nxt : ptr;
    v : bit_vector(0 to 3);
  end record;
  type arr is array (0 to 2) of ptr;
  subtype s is arr;
  type r is range 0 to s'length;
  type n2;
  type p2 is access n2;
  type n1 is record x : p2; end record;
  type n2 is record y : n1; end record;
  type parr is array (0 to 1) of p2;
  type r2 is range 0 to parr'length;
end;
