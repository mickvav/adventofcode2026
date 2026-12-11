<?php
function matcher($pattern,$barcode) {
	$j = 0;
	$l = strlen($barcode);
	for($i=0; $i < strlen($pattern); $i++, $j = ($j+1) % $l) {
		if ($pattern[$i] == "?") {
			continue;
		};
		if ($pattern[$i] == $barcode[$j]) {
			continue;
		};
		return false;
	};
	return true;
}

function compatible($p1,$p2) {
	for($i=0; $i < min(strlen($p1), strlen($p2)); $i++) {
		if ($p1[$i] == $p2[$i]) {
			continue;
		};
		if ($p1[$i] == "?" || $p2[$i] == "?") {
			continue;
		};
		return false;
	};
	return true;
};

function numbertobarcode($n) {
	$rn = $n;
	$res = "";
	$letters = ["","r","o","y","g","b","v"];
	while(true) {
		$res .= $letters[$rn % 7];
		$rn = intdiv($rn, 7);
		if ($rn == 0) {
			break;
		};
	};
	//echo($n." ".$res."\n");
	return $res;
};

function allchunksagree($chunks) {
	for($i=0; $i < count($chunks); $i++) {
		for($j=$i+1; $j<count($chunks); $j++) {
			if (!compatible($chunks[$i], $chunks[$j])) {
				return false;
			};	
		};
	};
	return true;
};
function shortestbarcodelength2($pattern) {
	for($l=1; $l<strlen($pattern); $l++) {
		$chunks = str_split($pattern, $l);
		if (allchunksagree($chunks)) {
			return $l;
		};
	};
	return strlen($pattern);
};
function shortestbarcodelength($pattern) {
	$i = 1;
	
	while(! matcher($pattern, numbertobarcode($i))) {
		$i += 1;
		if ($i % 100000 == 1) {
			echo(log($i)/log(7));
			echo("\n");
		}
	};
	$barcode = numbertobarcode($i);
	return strlen($barcode);
};

$f = fopen("input.txt","r");

$s=0;
$fullline="";
while(!feof($f)) {
	$line=fgets($f);
	echo($line);
	//$d = shortestbarcodelength(rtrim($line));
	//echo($d);
	echo("\n");
	//$s += $d;
	$fullline.=rtrim($line);
};
$s=shortestbarcodelength2($fullline);
echo($s);
?>
