package {
import flash.display.Sprite;
import flash.text.engine.*;
import flash.geom.Rectangle;
import flashx.textLayout.factory.StringTextLineFactory;
import flashx.textLayout.formats.*;
[SWF(width="800",height="500",backgroundColor="#ffffff")]
public class TlfProbe extends Sprite {
 public function TlfProbe(){
   var y:int=10;
   for each(var font:String in ["game_font","_sans","Arial"]){
    var format:TextLayoutFormat=new TextLayoutFormat();
    format.fontFamily=font;format.fontSize=24;format.direction=Direction.RTL;format.textAlign=TextAlign.RIGHT;format.fontLookup=FontLookup.EMBEDDED_CFF;
    var fac:StringTextLineFactory=new StringTextLineFactory();
    fac.spanFormat=format;fac.text="لا قيــــود";
    fac.compositionBounds=new Rectangle(0,0,800,100);
    fac.createTextLines(function(l:TextLine):void {
      var t:TextBlock=l.textBlock;
      trace(font,"line",l.width,l.textWidth,l.rawTextLength,l.specifiedWidth,t?"level "+t.bidiLevel+" text "+escape(t.content.rawText):"no block");
      l.x=400-l.width/2;l.y=y;addChild(l);y+=40;
    });
    for each(var suffix:String in ["","\u2029","\r"]){
      var b:TextBlock=new TextBlock(new TextElement(fac.text+suffix,new ElementFormat(new FontDescription(font),24)),null,null,"rotate0","roman",1);
      var line:TextLine=b.createTextLine(null,800);
      trace(font,"raw",escape(suffix),line.width,line.textWidth,line.rawTextLength,line.specifiedWidth);
      line.x=400-line.width/2;line.y=y;addChild(line);y+=40;
    }
   }
 }
}
}
