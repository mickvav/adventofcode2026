#!/usr/bin/perl
#
#  Find center
#
#  Super dirty - global variables, just get things done
%n;
%wd;
%x;
%y;
%corners;
while(<>) {
	chomp;
	($a,$b) = split(/\-/);
	if (! $a=~/^\d+$/) {
		continue;
	};
	@t = split(/,/, $b);
        for $c (@t) {
		if($c !~ /^\d+$/) {
			continue;
		};
		print("$a $c\n");
		$n{$a}{$c} = 1;
		$n{$c}{$a} = 1;
	};
};
$first_corner=-1;
for $k (keys(%n)) {
	@v = keys ( %{$n{$k}});
	$s = @v;
	# print($s);
	if ($s < 3) {
	     print("strict corner: $k\n");
	     if ($first_corner == -1) {
		     $first_corner = $k;
	     };
	     $corners{$k} = 1;
        };
	if ($s < 4) {
	     print("edge or corner: $k\n");
		$wd{$k} = 1;
	};
};


for $k (keys(%wd)) {
	print("wd0: $k $wd{$k} \n");
};

$done = 1;
while($done == 1) {
	$done = 0;
	for $k (keys(%wd)) {
		$d = $wd{$k};
		@nbrs = keys ( %{$n{$k}} );
		for $n (@nbrs) {
			if (not(exists($wd{$n}))) {
				$wd{$n} = $d + 1;
				$done = 1;
			};
		};
	};
};

$done = 1;
# initialise X axis
$pos = $first_corner;
$x{$pos} = 0;
$y{$pos} = 0;
while($done == 1) {
	$done = 0;
	@nbrs = keys( %{$n{$pos}} );
	for $n (@nbrs) {
		if ($wd{$n} == 1) {
			if (exists($x{$n})) {
				next;
			};
			$y{$n} = 0;
			$x{$n} = $x{$pos} + 1;
			$pos = $n;
			if (exists($corners{$n})) {
				$maxx = $x{$n};
			} else {
				$done = 1;
			};
			last;
		};
	};
};

#
#
use Data::Dumper;
# Y axis
$pos = $first_corner;
$x{$pos} = 0;
$y{$pos} = 0;
$done = 1;
while($done == 1) {
	$done = 0;
	@nbrs = keys( %{$n{$pos}} );
	for $n (@nbrs) {
		if ($wd{$n} == 1) {
			if (exists($y{$n})) {
				next;
			};
			$y{$n} = $y{$pos} + 1;
			$x{$n} = 0;
			$pos = $n;
			if (exists($corners{$n})) {
				$maxy = $y{$n};
			} else {
				$done = 1;
			};
			last;
		};
	};
};

print("Pre-fill: x:".Dumper(\%x));
print("Pre-fill: y:".Dumper(\%y));

# Fill in the coordinates

@row;
for $n (keys(%x)) {
	if (exists($y{$n}) and ($y{$n} == 0)) {
		push(@row, $n);
	};
};
print("MaxY: $maxy");
for($ypos = 0; $ypos <= $maxy; $ypos += 1) {
	@nextrow=();
	for $pos (@row) {
		@nbrs = keys( %{$n{$pos}} );
		for $nbr (@nbrs) {
			if (not(exists($y{$nbr}))) {
				$y{$nbr} = $ypos + 1;
				push(@nextrow, $nbr);
			};
		};
	};
	@row = @nextrow;
};
print("Post-fill: x:".Dumper(\%x));
@row = ();
for $n (keys(%y)) {
	if (exists($x{$n}) and ($x{$n} == 0)) {
		push(@row, $n);
	};
};
for($xpos = 0; $xpos <= $maxx; $xpos += 1) {
	@nextrow=();
	for $pos (@row) {
		@nbrs = keys( %{$n{$pos}} );
		for $nbr (@nbrs) {
			if (not(exists($x{$nbr}))) {
				$x{$nbr} = $xpos + 1;
				push(@nextrow, $nbr);
			};
		};
	};
	@row = @nextrow;
};

print("Post-fill: y:".Dumper(\%y));
$x_new1 = 47;
$x_new2 = 29;
$x_new3 = 56;
$y_new1 = 30;
$y_new2 = 59;
$y_new3 = 35;
#
# Q?
# x_new{2026} = ?
# y_new{2026} = ?

# x_new = a1*x + b1*y + c1
# y_new = a2*x + b2*y + c2
#
# x_new{1} = a1*x{1} + b1*y{1} + c1
# ...
# 
# | x{1}  y{1}  1 | |a1|   | x_new{1} |
# | x{2}  y{2}  1 |x|b1| = | x_new{2} |
# | x{3}  y{3}  1 | |c1|   | x_new{3} |
#
# (%i7) A ^^ -1;
#               [                   y2 - y3                   ]
#               [ ------------------------------------------- ]
#               [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#               [                                             ]
#               [                   x3 - x2                   ]
#(%o7)  Col 1 = [ ------------------------------------------- ]
#               [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#               [                                             ]
#               [                x2 y3 - x3 y2                ]
#               [ ------------------------------------------- ]
#               [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#         [                   y3 - y1                   ]
#         [ ------------------------------------------- ]
#         [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#         [                                             ]
#         [                   x1 - x3                   ]
# Col 2 = [ ------------------------------------------- ]
#         [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#         [                                             ]
#         [                x3 y1 - x1 y3                ]
#         [ ------------------------------------------- ]
#         [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#         [                   y1 - y2                   ]
#         [ ------------------------------------------- ]
#         [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#         [                                             ]
#         [                   x2 - x1                   ]
# Col 3 = [ ------------------------------------------- ]
#         [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#         [                                             ]
#         [                x1 y2 - x2 y1                ]
#         [ ------------------------------------------- ]
#         [ x2 y3 + x1 (y2 - y3) - x3 y2 + (x3 - x2) y1 ]
#
#
$det = $x{2} * $y{3} + $x{1} * ($y{2} - $y{3}) - $x{3} * $y{2} + ($x{3} - $x{2}) * $y{1};

print("Det: $det [$x{1}, $y{1}] , [$x{2}, $y{2}], [$x{3}, $y{3}]\n");

$Ai11 = ($y{2} - $y{3}) / $det;
$Ai21 = ($x{3} - $x{2}) / $det;
$Ai31 = ($x{2} * $y{3} - $x{3} * $y{2}) / $det;

$Ai12 = ($y{3} - $y{1}) / $det;
$Ai22 = ($x{1} - $x{3}) / $det;
$Ai32 = ($x{3} * $y{1} - $x{1} * $y{3}) / $det;

$Ai13 = ($y{1} - $y{2}) / $det;
$Ai23 = ($x{2} - $x{1}) / $det;
$Ai33 = ($x{1} * $y{2} - $x{2} * $y{1}) / $det;

$a1 = $Ai11 * $x_new1 + $Ai12 * $x_new2 + $Ai13 * $x_new3;
$b1 = $Ai21 * $x_new1 + $Ai22 * $x_new2 + $Ai23 * $x_new3;
$c1 = $Ai31 * $x_new1 + $Ai32 * $x_new2 + $Ai33 * $x_new3;

$a2 = $Ai11 * $y_new1 + $Ai12 * $y_new2 + $Ai13 * $y_new3;
$b2 = $Ai21 * $y_new1 + $Ai22 * $y_new2 + $Ai23 * $y_new3;
$c2 = $Ai31 * $y_new1 + $Ai32 * $y_new2 + $Ai33 * $y_new3;

$x_new = $x{2026} * $a1 + $y{2026} * $b1 + $c1;
$y_new = $x{2026} * $a2 + $y{2026} * $b2 + $c2;


#############



$max = 0;
$maxk = -1;
for $k (keys(%n)) {
	$cwd = $wd{$k};
	if ($cwd > $max) {
		$max = $cwd;
		$maxk = $k;
	};
};
for $k (keys(%wd)) {
	print(" $k $wd{$k} \n");
};


print($maxk);
print("\n$x_new,$y_new\n");
