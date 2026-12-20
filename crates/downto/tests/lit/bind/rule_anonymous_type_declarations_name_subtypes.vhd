-- An integer, floating, physical or constrained array type definition
-- defines an anonymous type and a named subtype (LRM 5.2.3.1, 5.2.4.1,
-- 5.3.2.1), so its name denotes a named entity of class subtype, not type
-- (LRM 7.2). GHDL 6.1.0 agrees; NVC 1.23.1 treats such names as of class type.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.classes package e.vhd
-- CHECK-NEXT: 67..69 mm -> work.classes.mm@unit
-- CHECK-NEXT: 149..152 bit -> std.standard.bit@type
-- CHECK-NEXT: 176..183 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 197..200 bit -> std.standard.bit@type
-- CHECK-NEXT: 251..258 integer -> std.standard.integer@type
-- CHECK-NEXT: 272..276 mark -> work.classes.mark@attribute
-- CHECK-NEXT: 280..283 len -> work.classes.len@type
-- CHECK-NEXT: 312..316 mark -> work.classes.mark@attribute
-- CHECK-NEXT: 320..324 int8 -> work.classes.int8@type
-- CHECK-NEXT: 353..357 mark -> work.classes.mark@attribute
-- CHECK-NEXT: 361..365 word -> work.classes.word@type
-- CHECK-NEXT: 394..398 mark -> work.classes.mark@attribute
-- CHECK-NEXT: 402..406 bits -> work.classes.bits@type
-- CHECK-NEXT: 432..436 mark -> work.classes.mark@attribute
-- CHECK-NEXT: 440..445 color -> work.classes.color@type
-- CHECK-NEXT: 477..484 integer -> std.standard.integer@type
-- CHECK-NEXT: 498..501 tag -> work.classes.tag@attribute
-- CHECK-NEXT: 505..508 len -> work.classes.len@type
-- CHECK-NOT: error
-- CHECK: e.vhd:505..508: error[DT0218]: len denotes the named subtype of an anonymous type declared as type len, not a named entity of class type
-- CHECK-NOT: error
-- FILE: e.vhd
package classes is
  type len is range 0 to 1000 units mm; cm = 10 mm; end units;
  type int8 is range -128 to 127;
  type word is array (1 to 4) of bit;
  type bits is array (natural range <>) of bit;
  type color is (red, green);
  attribute mark : integer;
  attribute mark of len : subtype is 1;
  attribute mark of int8 : subtype is 2;
  attribute mark of word : subtype is 3;
  attribute mark of bits : type is 4;
  attribute mark of color : type is 5;
  attribute tag : integer;
  attribute tag of len : type is 6;
end package;
