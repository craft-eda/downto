library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_bit_unsigned.all;
use work.alu_pkg.all;

entity bit_alu is
  generic (WIDTH : positive := 32);
  port (
    clk    : in  bit;
    enable : in  std_ulogic;
    funct  : in  std_ulogic_vector(3 downto 0);
    a, b   : in  bit_vector(WIDTH - 1 downto 0);
    result : out bit_vector(WIDTH - 1 downto 0);
    class  : out op_class_t;
    zero   : out bit
  );
end entity bit_alu;

architecture rtl of bit_alu is
  constant SHAMT_BITS : natural := 5;
  signal op  : alu_op_t;
  signal sum : bit_vector(WIDTH downto 0);
begin
  op <= decode(to_bitvector(funct));

  with funct select? class <=
    arith   when "000-",
    logic   when "001-" | "0100",
    shift   when "0101" | "011-" | "100-" | "1010",
    compare when "1011" | "1100",
    illegal when others;

  sum <= ('0' & a) + ('0' & b) when op = op_add else
         ('0' & a) - ('0' & b);

  execute : process (clk) is
    variable shamt : natural range 0 to 2 ** SHAMT_BITS - 1;
    variable r     : bit_vector(WIDTH - 1 downto 0);
  begin
    if clk'event and clk = '1' then
      if ?? enable then
        shamt := to_integer(b(SHAMT_BITS - 1 downto 0));
        case op is
          when op_add | op_sub => r := sum(WIDTH - 1 downto 0);
          when op_and => r := a and b;
          when op_or  => r := a or b;
          when op_xor => r := a xor b;
          when op_sll => r := a sll shamt;
          when op_srl => r := a srl shamt;
          when op_sla => r := std.standard."sla"(a, shamt);
          when op_sra => r := bit_vector(ieee.numeric_bit."sra"(ieee.numeric_bit.signed(a), shamt));
          when op_rol => r := a rol shamt;
          when op_ror => r := a ror shamt;
          when op_slt =>
            r := (0 => (a(WIDTH - 1) and not b(WIDTH - 1))
                       or (not (a(WIDTH - 1) xor b(WIDTH - 1)) and sum(WIDTH - 1)),
                  others => '0');
          when op_sltu =>
            r := (0 => sum(WIDTH), others => '0');
        end case;
        result <= r;
        zero   <= not (or r);
      end if;
    end if;
  end process execute;
end architecture rtl;
