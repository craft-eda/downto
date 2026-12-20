library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.periph_regs_pkg.all;

entity PERIPH is
	generic (
		GPIO_BITS   : positive range 1 to 32 := 16;
		PRESCALE_HI : natural := MAX_PRESCALE
	);
	port (
		clk, rst     : in  std_ulogic;
		\bus addr\   : in  unsigned(7 downto 0);
		\bus wdata\  : in  std_ulogic_vector(8 * BUS_BYTES - 1 downto 0);
		\bus we\     : in  std_ulogic;
		\bus rdata\  : out std_ulogic_vector(8 * BUS_BYTES - 1 downto 0);
		gpio_i       : in  std_ulogic_vector(GPIO_BITS - 1 downto 0);
		gpio_o       : out std_ulogic_vector(GPIO_BITS - 1 downto 0);
		\IRQ\        : out std_ulogic
	);
end entity Periph;

architecture RTL of periph is
	subtype bank_t is resets_t;
	signal bank       : bank_t := RESET_OF;
	signal \tick count\ : natural range 0 to PRESCALE_HI := 0;
	signal tick         : std_ulogic := '0';
begin
	assert PRESCALE_HI <= MAX_PRESCALE report BANNER severity failure;

	prescaler: process (clk) begin
		if rising_edge (clk) then
			tick <= '0';
			if \tick count\ >= to_integer(unsigned(bank(\Prescale\)(11 downto 0))) mod (PRESCALE_HI + 1) then
				\tick count\ <= 0; tick <= '1';
			else
				\tick count\ <= \tick count\ + 1;
			end if;
		end if;
	end process;

	registers : PROCESS (clk) IS
		variable id : reg_id_t;
	BEGIN
		IF Rising_Edge(clk) THEN
			if rst = '1' then
				bank <= RESET_OF;
			else
				bank(\gpio in\)(GPIO_BITS - 1 downto 0) <= gpio_i;
				if tick = '1' then
					bank(\STATUS\) <= std_ulogic_vector(unsigned(bank(\STATUS\)) + 1);
				end if;
				id := decode(to_integer(\bus addr\));
				if \bus we\ = '1' and id /= \gpio in\ and id /= \STATUS\ then
					bank(id) <= \bus wdata\;
				end if;
			end if;
		END IF;
	END PROCESS registers;

	\bus rdata\ <= bank(decode(to_integer(\bus addr\)));
	gpio_o      <= bank(\gpio out\)(GPIO_BITS - 1 downto 0);
	\IRQ\       <= or (bank(\STATUS\) and bank(\irq-mask\) and x"0000_00FF");
end architecture rtl;
