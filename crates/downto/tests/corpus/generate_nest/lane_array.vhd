-- An array of lanes whose function is chosen per lane by a case generate,
-- followed by zero, one or two register stages chosen by an if generate.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.lane_pkg.all;

entity lane_array is
  generic (
    LANES  : positive      := 6;
    WIDTH  : positive      := 8;
    STAGES : natural       := 1;
    KINDS  : kind_vector_t := default_kinds(6));
  port (
    clk  : in  std_ulogic;
    din  : in  word_array_t(0 to LANES - 1)(WIDTH - 1 downto 0);
    dout : out word_array_t(0 to LANES - 1)(WIDTH - 1 downto 0));
end entity lane_array;

architecture rtl of lane_array is
  signal result : word_array_t(0 to LANES - 1)(WIDTH - 1 downto 0);
begin
  assert KINDS'length >= LANES
    report "lane_array: " & natural'image(KINDS'length) & " kinds for "
           & natural'image(LANES) & " lanes"
    severity failure;

  lanes_gen : for i in 0 to LANES - 1 generate
    constant KIND : lane_kind_t := KINDS(KINDS'low + i);
    signal word   : std_ulogic_vector(WIDTH - 1 downto 0);
  begin
    word <= din(i);

    kind_sel : case KIND generate
      when pass_alt : pass =>
        result(i) <= word;

      when invert_alt : invert =>
        result(i) <= not word;

      when reverse_alt : reverse =>
        bits : for b in 0 to WIDTH - 1 generate
          result(i)(b) <= word(WIDTH - 1 - b);
        end generate bits;

      when popcount_alt : popcount =>
        constant LEVELS : natural := ceil_log2(WIDTH);

        type tree_t is array (0 to LEVELS, 0 to WIDTH - 1) of natural range 0 to WIDTH;

        -- Number of partial sums on a tree level.
        function nodes (level : natural) return positive is
        begin
          return (WIDTH + 2 ** level - 1) / 2 ** level;
        end function nodes;

        signal tree : tree_t := (others => (others => 0));
      begin
        leaves : for b in 0 to WIDTH - 1 generate
          tree(0, b) <= 1 when word(b) = '1' else 0;
        end generate leaves;

        tree_levels : for l in 1 to LEVELS generate
          sums : for j in 0 to nodes(l) - 1 generate
            pair : if both : 2 * j + 1 < nodes(l - 1) generate
              tree(l, j) <= tree(l - 1, 2 * j) + tree(l - 1, 2 * j + 1);
            else single : generate
              tree(l, j) <= tree(l - 1, 2 * j);
            end single;
            end generate pair;
          end generate sums;
        end generate tree_levels;

        result(i) <= std_ulogic_vector(to_unsigned(tree(LEVELS, 0), WIDTH));
      end popcount_alt;

      when parity_alt : parity =>
        result(i) <= (0 => xor word, others => '0');

      when swap_alt : others =>
        constant H : natural := WIDTH / 2;
      begin
        odd : if H = 0 generate
          result(i) <= word;
        else generate
          result(i) <= word(H - 1 downto 0) & word(WIDTH - 1 downto H);
        end generate odd;
      end swap_alt;
    end generate kind_sel;
  end generate lanes_gen;

  outputs : if comb : STAGES = 0 generate
    dout <= result;
  elsif single : STAGES = 1 generate
    regs : for i in 0 to LANES - 1 generate
      reg : process (clk) is
      begin
        if rising_edge(clk) then
          dout(i) <= result(i);
        end if;
      end process reg;
    end generate regs;
  else deep : generate
    type pipe_t is array (1 to STAGES) of word_array_t(0 to LANES - 1)(WIDTH - 1 downto 0);
    signal pipe : pipe_t;
  begin
    shift : process (clk) is
    begin
      if rising_edge(clk) then
        pipe(1) <= result;
        for s in 2 to STAGES loop
          pipe(s) <= pipe(s - 1);
        end loop;
      end if;
    end process shift;
    dout <= pipe(STAGES);
  end deep;
  end generate outputs;
end architecture rtl;
