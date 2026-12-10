program day3;

{$mode objfpc}

uses
	Sysutils, Math;
const
	C_FNAME = 'input.txt';
var 
	s: String;
	c: Char;
	f: TextFile;
	l: integer;
	x,y: integer;
	sz : integer;
	szx: integer;
	szy: integer;
	map : array of array of boolean;
	found : integer;
begin
	AssignFile(f, C_FNAME);
	reset(f);
	l := 0;
	y := 0;
	while not(eof(f)) do
	begin
		readln(f,s);
		if l = 0 then
		begin
			l := Length(s);
			SetLength(map, l, l);
		end;
		x := 0;
		for c in s do
		begin
			if c = '#' then
				map[y][x] := true;
			x := x + 1;
		end;
		y := y + 1;
	end;
	CloseFile(f);
	found := 0;
	for x:=0 to l-1 do
		for y:=0 to l-1 do
			begin
				if map[y][x] then
				begin
					
					for sz:=1 to min(l-1-x, l-1-y) do
						if map[y+sz][x] and map[y][x+sz] and map[y+sz][x+sz] then
						begin
							found := found + 1;
						end;
				end;
			end;
	writeln(found);
	found := 0;
	for x:=0 to l-1 do
		for y:=0 to l-1 do
			begin
				if map[y][x] then
					for szx:=1 to min(l-1-x, l-1-y) do
						for szy:=0 to min( l - szx - y-1, x) do
							if map[y+szy][x+szx] and map[y+szx][x-szy] and map[y + szx + szy][x+szx - szy] then
						begin
							found := found + 1;
						end;
			end;
	writeln(found);
	
end.		

