-- No variable or subelement of it is identified by more than one element
-- of an aggregate target (LRM 10.6.2.1). The whole of v and its element
-- v(0) are both named; both reference tools accept it, against the text.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 84..90 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 84..85 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 89..90 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 121..127 0 to 2 : std.standard.integer range
-- CHECK-NEXT: 121..122 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 126..127 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 142..151 (v, v(0)) : std.standard.bit_vector
-- CHECK-NEXT: 143..144 v : std.standard.bit_vector
-- CHECK-NEXT: 146..150 v(0) : error
-- CHECK-NEXT: 146..147 v : std.standard.bit_vector
-- CHECK-NEXT: 148..149 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 155..156 w : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:146..150: error[DT0321]: v is identified by more than one element of the aggregate target
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
    variable v : bit_vector(0 to 1);
    variable w : bit_vector(0 to 2);
  begin
    (v, v(0)) := w;
    wait;
  end process;
end;
