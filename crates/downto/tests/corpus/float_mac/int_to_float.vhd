library fp_lib;
context fp_lib.fp_ctx;
use fp_lib.fp_util.all;

-- Converts an unsigned integer to IEEE single precision, truncating.
entity int_to_float is
  generic (WIDTH : positive range 2 to 32 := 24);
  port (
    value  : in  unsigned(WIDTH - 1 downto 0);
    result : out \fp-bits\
  );
end entity int_to_float;

architecture rtl of int_to_float is
  constant BIAS : natural := 127;
begin
  convert : process (all) is
    variable lead : natural;
    variable mant : unsigned(WIDTH - 1 downto 0);
    variable frac : unsigned(22 downto 0);
  begin
    lead := 0;
    for i in value'range loop
      exit when value(i) = '1';
      lead := lead + 1;
    end loop;
    if lead = WIDTH then
      result <= (others => '0');
    else
      mant := value sll lead;
      frac := (others => '0');
      if WIDTH > 1 then
        for i in 0 to minimum(WIDTH - 2, 22) loop
          frac(22 - i) := mant(WIDTH - 2 - i);
        end loop;
      end if;
      result <= '0' & std_ulogic_vector(to_unsigned(BIAS + WIDTH - 1 - lead, 8)) & std_ulogic_vector(frac);
    end if;
  end process convert;
end architecture rtl;
