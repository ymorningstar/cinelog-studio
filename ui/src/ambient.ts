export type Channel = "projector" | "rain" | "vinyl" | "cafe" | "noise";
export const CHANNEL_LABELS: Record<Channel,string> = { projector:"35mm projector", rain:"rain on glass", vinyl:"vinyl crackle", cafe:"late-night café", noise:"brown / pink noise" };
export class AmbientMixer {
  private context: AudioContext | null = null; private gains = new Map<Channel, GainNode>();
  private nodes: AudioNode[] = []; private started = false;
  ensure(): AudioContext {
    if (!this.context) { this.context = new AudioContext(); const master=this.context.createGain(); master.gain.value=0.6; master.connect(this.context.destination); this.master=master; this.build(); }
    return this.context;
  }
  private master: GainNode | null = null;
  private build() {
    const ctx=this.context!; const master=this.master!;
    const makeNoise=(seconds:number,brown=false)=>{ const buffer=ctx.createBuffer(1,ctx.sampleRate*seconds,ctx.sampleRate); const data=buffer.getChannelData(0); let last=0; for(let i=0;i<data.length;i++){ const white=Math.random()*2-1; if(brown){ last=(last+0.02*white)/1.02; data[i]=last*3.5; } else data[i]=white; } const source=ctx.createBufferSource(); source.buffer=buffer; source.loop=true; return source; };
    const connect=(node:AudioNode, channel:Channel, gainValue:number, filter?:BiquadFilterNode)=>{ const gain=ctx.createGain(); gain.gain.value=gainValue; if(filter){node.connect(filter);filter.connect(gain)}else node.connect(gain); gain.connect(master); this.gains.set(channel,gain); this.nodes.push(node); };
    const rain=makeNoise(4,true); const rainFilter=ctx.createBiquadFilter(); rainFilter.type="highpass"; rainFilter.frequency.value=1800; connect(rain,"rain",0.10,rainFilter);
    const vinyl=makeNoise(3,false); const vinylFilter=ctx.createBiquadFilter(); vinylFilter.type="bandpass"; vinylFilter.frequency.value=2400; connect(vinyl,"vinyl",0.025,vinylFilter);
    const cafe=makeNoise(5,true); const cafeFilter=ctx.createBiquadFilter(); cafeFilter.type="lowpass"; cafeFilter.frequency.value=700; connect(cafe,"cafe",0.08,cafeFilter);
    const noise=makeNoise(6,true); connect(noise,"noise",0.06);
    const hum=ctx.createOscillator(); hum.type="sawtooth"; hum.frequency.value=48; const humFilter=ctx.createBiquadFilter(); humFilter.type="lowpass"; humFilter.frequency.value=180; connect(hum,"projector",0.035,humFilter);
    this.nodes.forEach(node=>{ if("start" in node) (node as AudioBufferSourceNode|OscillatorNode).start(); }); this.started=true;
  }
  set(channel:Channel,value:number){ const gain=this.gains.get(channel); if(gain&&this.context) gain.gain.setTargetAtTime(value,this.context.currentTime,0.08); }
  mute(muted:boolean){ if(this.master&&this.context) this.master.gain.setTargetAtTime(muted?0:0.6,this.context.currentTime,0.1); }
  close(){ this.nodes.forEach(node=>{ try{(node as AudioBufferSourceNode).stop?.();}catch{} }); void this.context?.close(); this.context=null; this.started=false; this.gains.clear(); }
  get running(){ return this.started; }
}
