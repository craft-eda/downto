-- A block statement elaborates its header, generics then ports, as an
-- instance does, and then its declarations (LRM 14.5.2, 14.3): an open
-- port takes the index ranges of its actual (LRM 5.3.2.2). A guard
-- condition declares the implicit signal GUARD of type BOOLEAN (LRM 11.2).
-- Nested blocks are elaborated in turn, each with its own path.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   port clk : in bit
-- CHECK-NEXT:   port d : in bit_vector(7 downto 0)
-- CHECK-NEXT:   signal en : boolean
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic init : bit = '1'
-- CHECK-NEXT:     port x : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port y : in bit_vector(7 downto 0)
-- CHECK-NEXT:     signal guard : boolean
-- CHECK-NEXT:     constant twice : natural = 8
-- CHECK-NEXT:     signal inner : bit_vector(7 downto 0)
-- CHECK-NEXT:     nested: block
-- CHECK-NEXT:       constant again : natural = 9
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  port (clk : in bit; d : in bit_vector(7 downto 0));
end entity;
architecture rtl of top is
  signal en : boolean;
begin
  b : block (en) is
    generic (w : positive; init : bit := '1');
    generic map (w => 4);
    port (x : in bit_vector(w - 1 downto 0); y : in bit_vector);
    port map (x => d(3 downto 0), y => d);
    constant twice : natural := w * 2;
    signal inner : bit_vector(twice - 1 downto 0);
  begin
    nested : block is
      constant again : natural := twice + 1;
    begin
    end block;
  end block;
end architecture;
