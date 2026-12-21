-- Checks of aggregate values (LRM 9.3.3): an initial value whose length
-- differs from its subtype (DT0401, 5.3.2.2), a choice outside the index
-- subtype (DT0400), an element outside the element subtype, of an array or
-- of a record (DT0400), subaggregates with different index ranges
-- (DT0410), a range choice whose value has another length (DT0401), and a
-- positional aggregate whose index range leaves the index subtype
-- (DT0400). The ok_ constants are the clean twins. GHDL 6.1.0 rejects each
-- bad_ constant alone; NVC 1.23.1 rejects each but bad_field, whose element
-- check (9.3.3.2) it does not make.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.ok_len = "1010" (3 downto 0)
-- CHECK-NEXT:   constant work.p.bad_len : error
-- CHECK-NEXT:   constant work.p.ok_choice = "1" (0 to 0)
-- CHECK-NEXT:   constant work.p.bad_choice : error
-- CHECK-NEXT:   type work.p.small_vec = array (<>)
-- CHECK-NEXT:   constant work.p.ok_elem = (1, 3) (0 to 1)
-- CHECK-NEXT:   constant work.p.bad_elem : error
-- CHECK-NEXT:   constant work.p.ok_field = (prescale => 200, fast => true)
-- CHECK-NEXT:   constant work.p.bad_field : error
-- CHECK-NEXT:   type work.p.umat = array (<>, <>)
-- CHECK-NEXT:   constant work.p.ok_rows = (1, 2, 4, 5) (0 to 1) (0 to 1)
-- CHECK-NEXT:   constant work.p.bad_rows : error
-- CHECK-NEXT:   constant work.p.ok_slice = "101" (0 to 2)
-- CHECK-NEXT:   constant work.p.bad_slice : error
-- CHECK-NEXT:   subtype work.p.idx = range 0 to 1
-- CHECK-NEXT:   type work.p.short_vec = array (<>)
-- CHECK-NEXT:   constant work.p.ok_short = "10" (0 to 1)
-- CHECK-NEXT:   constant work.p.bad_short : error
-- CHECK-NEXT: t.vhd:128..138: error[DT0401]: value of length 2 does not match the length 4 of bit_vector
-- CHECK-NEXT: t.vhd:228..230: error[DT0400]: choice -1 is outside the index subtype natural
-- CHECK-NEXT: t.vhd:391..392: error[DT0400]: value 5 is outside the range 0 to 3 of integer
-- CHECK-NEXT: t.vhd:594..597: error[DT0400]: value 300 is outside the range 0 to 255 of integer
-- CHECK-NEXT: t.vhd:773..779: error[DT0410]: subaggregate has index range 0 to 1, but an earlier one has 0 to 2
-- CHECK-NEXT: t.vhd:885..889: error[DT0401]: value of length 2 does not match the length 3 of its choice
-- CHECK-NEXT: t.vhd:1063..1078: error[DT0400]: the aggregate of 3 elements has index range 0 to 2, outside the index subtype idx
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant ok_len : bit_vector(3 downto 0) := ('1', '0', '1', '0');
  constant bad_len : bit_vector(3 downto 0) := ('1', '0');
  constant ok_choice : bit_vector := (0 => '1');
  constant bad_choice : bit_vector := (-1 => '1');
  type small_vec is array (natural range <>) of natural range 0 to 3;
  constant ok_elem : small_vec := (1, 3);
  constant bad_elem : small_vec := (1, 5);
  type cfg is record
    prescale : natural range 0 to 255;
    fast : boolean;
  end record;
  constant ok_field : cfg := (prescale => 200, fast => true);
  constant bad_field : cfg := (prescale => 300, fast => true);
  type umat is array (natural range <>, natural range <>) of integer;
  constant ok_rows : umat := ((1, 2), (4, 5));
  constant bad_rows : umat := ((1, 2, 3), (4, 5));
  constant ok_slice : bit_vector := (0 to 2 => "101");
  constant bad_slice : bit_vector := (0 to 2 => "10");
  subtype idx is natural range 0 to 1;
  type short_vec is array (idx range <>) of bit;
  constant ok_short : short_vec := ('1', '0');
  constant bad_short : short_vec := ('1', '0', '1');
end package;
