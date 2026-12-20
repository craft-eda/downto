-- Constraints on the subtype, on its marks or on the elements make a
-- signal fully constrained, and so does a subtype given by an attribute.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).words : array (std.standard.natural (base std.standard.integer) range <>) of std.standard.bit_vector
-- CHECK-NEXT: implicit "=" [work.e(a).words, work.e(a).words return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).words, work.e(a).words return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.e(a).words, work.e(a).words return work.e(a).words]
-- CHECK-NEXT: implicit "&" [work.e(a).words, std.standard.bit_vector return work.e(a).words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, work.e(a).words return work.e(a).words]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, std.standard.bit_vector return work.e(a).words]
-- CHECK-NEXT: subtype work.e(a).byte_words : work.e(a).words(open)(7 downto 0)
-- CHECK-NEXT: type work.e(a).frame : record (payload)
-- CHECK-NEXT: implicit "=" [work.e(a).frame, work.e(a).frame return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).frame, work.e(a).frame return std.standard.boolean]
-- CHECK-NEXT: field work.e(a).frame.payload : std.standard.bit_vector
-- CHECK-NEXT: constant work.e(a).init : std.standard.bit_vector(3 downto 0)
-- CHECK-NEXT: signal work.e(a).mem : work.e(a).words(0 to 15)(7 downto 0)
-- CHECK-NEXT: signal work.e(a).bytes : work.e(a).byte_words(0 to 3) (base work.e(a).words)
-- CHECK-NEXT: signal work.e(a).held : work.e(a).frame(payload(7 downto 0))
-- CHECK-NEXT: signal work.e(a).copy : std.standard.bit_vector
-- CHECK-NEXT: signal work.e(a).elem : std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type words is array (natural range <>) of bit_vector;
  subtype byte_words is words(open)(7 downto 0);
  type frame is record
    payload : bit_vector;
  end record;
  constant init : bit_vector(3 downto 0) := "0000";
  signal mem : words(0 to 15)(7 downto 0);
  signal bytes : byte_words(0 to 3);
  signal held : frame(payload(7 downto 0));
  signal copy : init'subtype;
  signal elem : byte_words'element;
begin
end;
