entity banner is
end entity banner;

architecture sim of banner is
  type text_t is array (positive range <>) of character;
  constant TITLE : text_t := text_t("ready");
begin
  show : process is
    variable blanks : natural := 0;
  begin
    for i in TITLE'range loop
      if TITLE(i) = ' ' then
        blanks := blanks + 1;
      end if;
    end loop;
    report "blanks: " & integer'image(blanks);
    report "title of " & integer'image(TITLE'length) & " characters";
    wait;
  end process show;
end architecture sim;
