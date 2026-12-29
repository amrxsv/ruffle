package {
  import flash.display.Sprite;
  import flash.text.engine.*;
  import flash.text.TextField;
  import flash.text.TextFormat;
  import flash.events.MouseEvent; import flash.utils.setTimeout;
  [SWF(width="640",height="480",frameRate="20",backgroundColor="#f8fafc")]
  public class BidiQA extends Sprite {
    private var page:int = 0;
    private var samples:Array = [
      ["Ali مرحبا 123 B.", "Ali مرحبا 123 B.", "لا قيــــود", "سَلَامٌ (v2.1) ٤٢!", "A [مرحبا (42)] B", "A \u2066SKU-42\u2069 مرحبا.", "עברית 45 ABC", "ABC 123"],
      ["سعر ١٢٫٥٠ USD", "A \u2067مرحبا ١٢\u2069 B", "بب ب\u200cب ب\u200dب", "بتّ بَت بِت بُت", "A \u202e123\u202c مرحبا", "ID: لا (A-12) 2026.", "A مرحبا 123 B.", "A مرحبا 123 B."]
    ];
    public function BidiQA() { draw();if(loaderInfo.parameters.cycle)setTimeout(change,3600,null);stage.addEventListener(MouseEvent.CLICK,change); }
    private function change(e:MouseEvent):void {page=1-page;draw();}
    private function label(value:String,x:int,y:int):void {
      var tf:TextField=new TextField();tf.defaultTextFormat=new TextFormat("_sans",16,0x294665);
      tf.width=620;tf.height=26;tf.x=x;tf.y=y;tf.text=value;tf.selectable=false;addChild(tf);
    }
    private function draw():void {
      while(numChildren) removeChildAt(0);
      graphics.clear();graphics.lineStyle(1,0xb9cad8);
      graphics.moveTo(352,42);graphics.lineTo(352,468);
      label("FTE   /   "+(page+1)+" of 2      Click for next page      |      Center guide at x = 352",12,8);
      for(var i:int=0;i<8;i++){
        var rtl:int=page==0?(i==0?0:1):(i==7?0:1);
        var s:String=samples[page][i];
        var fd:FontDescription=new FontDescription("_sans");
        var b:TextBlock=new TextBlock(new TextElement(s,new ElementFormat(fd,26,0x15263e)),null,null,"rotate0","roman",rtl);
        if(page==1)b.bidiLevel=rtl;
        var l:TextLine=b.createTextLine(null,504);
        l.y=47+i*53;l.x=352-l.width/2;
        addChild(l);label((rtl?"RTL":"LTR")+" "+b.bidiLevel,10,l.y+5);
        trace(page,i,b.bidiLevel,l.width,l.textWidth,l.specifiedWidth,l.rawTextLength,s.length,b.content.rawText==s);
      }
    }
  }
}
