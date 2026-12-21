library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library vip;
use vip.mem_model_pkg.all;

entity byte_ram_tb is
  generic (
    ADDR_BITS  : positive := 8;
    DATA_BITS  : positive := 32;
    TRANSFERS  : positive := 200
  );
end entity byte_ram_tb;

architecture bfm of byte_ram_tb is
  constant BYTES : positive := DATA_BITS / 8;
  shared variable model : mem_model_t;

  signal clk     : std_ulogic := '0';
  signal en      : std_ulogic := '0';
  signal byte_we : std_ulogic_vector(BYTES - 1 downto 0) := (others => '0');
  signal addr    : unsigned(ADDR_BITS - 1 downto 0) := (others => '0');
  signal wdata   : std_ulogic_vector(DATA_BITS - 1 downto 0) := (others => '0');
  signal rdata   : std_ulogic_vector(DATA_BITS - 1 downto 0);
  signal running : boolean := true;
begin
  clk <= not clk after 4 ns when running;

  dut : entity work.byte_ram
    generic map (ADDR_BITS => ADDR_BITS, DATA_BITS => DATA_BITS)
    port map (clk, en, byte_we, addr, wdata, rdata);

  driver : process is
    variable seed : unsigned(31 downto 0) := x"1234_5678";

    impure function random(bits : positive) return unsigned is
      variable r : unsigned(bits - 1 downto 0);
    begin
      for i in r'range loop
        seed := seed(30 downto 0) & (seed(31) xor seed(21) xor seed(1) xor seed(0));
        r(i) := seed(0);
      end loop;
      return r;
    end function;

    procedure bus_write(a : natural; d : std_ulogic_vector; be : std_ulogic_vector) is
    begin
      en <= '1';
      byte_we <= be;
      addr <= to_unsigned(a, ADDR_BITS);
      wdata <= d;
      wait until rising_edge(clk);
      en <= '0';
      byte_we <= (others => '0');
      model.write(a, d, be);
    end procedure;

    procedure bus_read(a : natural; result : out std_ulogic_vector) is
    begin
      en <= '1';
      addr <= to_unsigned(a, ADDR_BITS);
      wait until rising_edge(clk);
      en <= '0';
      wait until falling_edge(clk);
      result := rdata;
    end procedure;

    variable a        : natural;
    variable got      : std_ulogic_vector(DATA_BITS - 1 downto 0);
    variable expected : std_ulogic_vector(DATA_BITS - 1 downto 0);
    variable errors   : natural := 0;
  begin
    model.configure(DATA_BITS);
    wait until rising_edge(clk);
    for i in 1 to TRANSFERS loop
      a := to_integer(random(ADDR_BITS));
      if random(2) /= "00" then
        bus_write(a, std_ulogic_vector(random(DATA_BITS)), std_ulogic_vector(random(BYTES)));
      elsif model.written(a) then
        bus_read(a, got);
        expected := model.read(a);
        for b in 0 to BYTES - 1 loop
          if expected(8 * b + 7 downto 8 * b) /= (7 downto 0 => 'U')
             and got(8 * b + 7 downto 8 * b) /= expected(8 * b + 7 downto 8 * b) then
            errors := errors + 1;
            report "mismatch at " & integer'image(a) & " byte " & integer'image(b)
              severity error;
          end if;
        end loop;
      end if;
    end loop;
    report integer'image(model.population) & " words touched, " &
           integer'image(errors) & " errors";
    model.clear;
    assert model.population = 0 severity failure;
    report "protected_mem_model: PASS";
    running <= false;
    wait for 8 ns;
    std.env.finish;
  end process driver;
end architecture bfm;
