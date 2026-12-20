-- RUN: downto lex %s | FileCheck %s
-- A complete VHDL-2008 unit lexes without diagnostics.
library ieee;
context ieee.ieee_std_context;
entity fifo is
  generic (DEPTH : positive := 2#1_0000#; WIDTH : positive := 8);
  port (
    clk, rst  : in  std_ulogic;
    din       : in  std_ulogic_vector(WIDTH-1 downto 0);
    dout      : out std_ulogic_vector(WIDTH-1 downto 0);
    full      : out std_ulogic
  );
end entity fifo;
architecture rtl of fifo is
  type ram_t is array (0 to DEPTH-1) of std_ulogic_vector(din'range);
  signal ram : ram_t := (others => (others => '0'));
  signal count : natural range 0 to DEPTH := 0;
begin
  full <= '1' when count = DEPTH else '0';
  process (clk) is
  begin
    if rising_edge(clk) then
      if ?? rst then
        count <= 0;
      elsif din ?= 8UX"A5" then
        report "match at " & integer'image(count) severity note;
      end if;
    end if;
  end process;
end architecture rtl;
-- CHECK: Context context
-- CHECK: BasedLiteral 2#1_0000#
-- CHECK: Identifier ram_t
-- CHECK: Identifier din
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Range range
-- CHECK: CharacterLiteral '0'
-- CHECK: Condition ??
-- CHECK: MatchEqual ?=
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: BitStringLiteral 8UX"A5"
-- CHECK: StringLiteral "match at "
-- CHECK: Identifier integer
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier image
-- CHECK: Architecture architecture
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier rtl
-- CHECK-NEXT: Semicolon ;
-- CHECK-NOT: Invalid
